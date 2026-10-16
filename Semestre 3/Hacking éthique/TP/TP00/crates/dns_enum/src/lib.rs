//! dns_enum : énumération de sous-domaines par dictionnaire.
//!
//! Génère `mot.domaine` pour chaque mot d'une wordlist, résout via
//! `ToSocketAddrs` (résolveur système) et produit un fichier au format
//! `SweepFile` → chaînable directement vers `port_scan`.

use anyhow::Context;
use std::net::ToSocketAddrs;
use std::path::Path;
use std::time::Duration;
use tp_common::{Controle, Emitter, ScanConfig, ScanOutcome, run_scan};
use tp_proto::{Hote, SweepFile, ToolEvent};

/// Génère les candidats `mot.domaine` (un par ligne non vide).
pub fn sous_domaines(mots: &[String], domaine: &str) -> Vec<String> {
    let d = domaine.trim().trim_end_matches('.');
    mots.iter()
        .map(|m| m.trim())
        .filter(|m| !m.is_empty())
        .map(|m| {
            if m.ends_with(d) || m.ends_with(&format!(".{d}")) {
                m.to_string()
            } else {
                format!("{m}.{d}")
            }
        })
        .collect()
}

/// Résout `nom` en hôte (première adresse IPv4, sinon IPv6).
pub fn resoudre(nom: &str, timeout: Duration) -> Option<Hote> {
    // ToSocketAddrs n'expose pas de timeout : on exécute dans un thread
    // borné si besoin. Le résolveur système timeout seul (~5 s).
    let _ = timeout;
    let addrs: Vec<_> = (nom, 0).to_socket_addrs().ok()?.collect();
    let ip = addrs
        .iter()
        .find(|a| a.is_ipv4())
        .or_else(|| addrs.first())?;
    Some(Hote {
        ip: ip.ip().to_string(),
        nom: nom.to_string(),
        latence_ms: None,
        ttl: None,
        os: String::new(),
    })
}

/// Paramètres d'exécution.
pub struct Params {
    pub domaine: String,
    pub noms: Vec<String>,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
    pub desc: String,
}

/// Lance l'énumération : événements `Start`/`Hit`/`Done`.
pub fn executer(
    p: Params,
    controle: &Controle,
    events: &Emitter,
) -> anyhow::Result<ScanOutcome<String, Hote>> {
    events.emit(&ToolEvent::Start {
        tool: "dns_enum".into(),
        total: p.noms.len() as u64,
        desc: p.desc.clone(),
    });
    let cfg = ScanConfig {
        tool: "dns_enum".into(),
        found_label: "résolus".into(),
        threads: p.threads,
        timeout: p.timeout,
        delai: p.delai,
    };
    let timeout = p.timeout;
    let out = run_scan(
        p.noms.clone(),
        &cfg,
        controle,
        events,
        move |nom, _cfg| resoudre(nom, timeout),
        |_| {},
    );
    for h in &out.resultats {
        events.emit(&ToolEvent::Hit {
            data: serde_json::json!({"nom": h.nom, "ip": h.ip}),
        });
        events.hit(&format!("[+] {} -> {}", h.nom, h.ip));
    }
    Ok(out)
}

/// Construit le fichier de sortie (format `SweepFile` compatible
/// avec l'entrée `hotes` de `port_scan`).
pub fn sweep_file(domaine: &str, hotes: Vec<Hote>) -> SweepFile {
    SweepFile {
        tool: "dns_enum".into(),
        date: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        hotes: hotes
            .into_iter()
            .map(|h| Hote {
                nom: if h.nom.is_empty() {
                    domaine.to_string()
                } else {
                    h.nom
                },
                ..h
            })
            .collect(),
    }
}

/// Charge une wordlist (une ligne = un préfixe de sous-domaine).
pub fn charger_wordlist(path: &Path) -> anyhow::Result<Vec<String>> {
    let contenu = std::fs::read_to_string(path)
        .with_context(|| format!("wordlist introuvable : {}", path.display()))?;
    Ok(contenu
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genere_les_sous_domaines() {
        let mots = vec!["www".into(), "mail".into(), "".into(), "x.y".into()];
        let n = sous_domaines(&mots, "example.com");
        assert_eq!(
            n,
            vec!["www.example.com", "mail.example.com", "x.y.example.com"]
        );
        // Suffixe déjà présent : pas de doublon.
        let m2 = vec!["www.example.com".into()];
        assert_eq!(sous_domaines(&m2, "example.com"), vec!["www.example.com"]);
    }

    #[test]
    fn resoudre_localhost() {
        // /etc/hosts résout localhost hors-ligne : test déterministe.
        let h = resoudre("localhost", Duration::from_secs(2));
        assert!(h.is_some());
        let h = h.unwrap();
        assert!(h.ip == "127.0.0.1" || h.ip == "::1");
        assert_eq!(h.nom, "localhost");
        assert!(resoudre("c3po-nexiste-pas.invalid", Duration::from_secs(1)).is_none());
    }

    #[test]
    fn sweep_file_compatible() {
        let f = sweep_file(
            "x.tld",
            vec![Hote {
                ip: "1.2.3.4".into(),
                nom: "a.x.tld".into(),
                latence_ms: None,
                ttl: None,
                os: String::new(),
            }],
        );
        // Le format doit être lisible par `lire_json::<SweepFile>`
        // (consommé tel quel par port_scan).
        let s = serde_json::to_string(&f).unwrap();
        let lu: SweepFile = serde_json::from_str(&s).unwrap();
        assert_eq!(lu.hotes[0].nom, "a.x.tld");
        assert_eq!(lu.tool, "dns_enum");
    }
}
