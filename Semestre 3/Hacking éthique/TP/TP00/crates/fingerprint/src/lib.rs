//! fingerprint — empreinte HTTP : status, serveur, titre, headers.

use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

/// Empreinte d'une URL.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Empreinte {
    pub url: String,
    pub code: u16,
    /// En-tête `Server` (vide si absent).
    pub serveur: String,
    /// `<title>` extrait du corps HTML (vide si absent).
    pub titre: String,
    /// `Location` si redirection.
    pub redirection: String,
    /// Tous les en-têtes `nom: valeur`.
    pub headers: Vec<String>,
}

/// Document de sortie `fingerprint` (branchable sur `sortie` / `filtre`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FingerprintFile {
    pub tool: String,
    pub date: String,
    pub empreintes: Vec<Empreinte>,
}

/// Extrait le `<title>` d'un document HTML (insensible à la casse).
pub fn extraire_titre(html: &str) -> String {
    let re = regex::Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap();
    re.captures(html)
        .map(|c| c[1].trim().replace('\n', " ").to_string())
        .unwrap_or_default()
}

/// GET sur `url` → empreinte. `None` si erreur réseau.
pub fn sonder(agent: &ureq::Agent, url: &str) -> Option<Empreinte> {
    let mut rep = agent.get(url).header("Connection", "close").call().ok()?;
    let code = rep.status().as_u16();
    let mut headers = Vec::new();
    for (nom, val) in rep.headers() {
        headers.push(format!("{nom}: {}", val.to_str().unwrap_or("?")));
    }
    let serveur = rep
        .headers()
        .get("server")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let redirection = rep
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let corps = rep.body_mut().read_to_string().unwrap_or_default();
    let titre = extraire_titre(&corps);
    Some(Empreinte {
        url: url.to_string(),
        code,
        serveur,
        titre,
        redirection,
        headers,
    })
}

/// Lit les cibles : document `PortsFile` (port_scan), doc `foreach_item`
/// (port ou liste de ports), ou liste brute d'URLs.
pub fn lire_cibles_json(fichier: &Path) -> anyhow::Result<Vec<String>> {
    let brut = std::fs::read_to_string(fichier)
        .with_context(|| format!("cibles introuvables : {}", fichier.display()))?;
    // PortsFile direct ?
    if let Ok(pf) = serde_json::from_str::<tp_proto::PortsFile>(&brut) {
        return Ok(fuzzing_http::http::urls_depuis_ports(&pf));
    }
    // foreach_item / liste.
    let v: serde_json::Value = serde_json::from_str(&brut).context("JSON cibles invalide")?;
    let item = v.get("item").cloned().unwrap_or(v);
    if let Ok(p) = serde_json::from_value::<tp_proto::PortOuvert>(item.clone()) {
        let pf = tp_proto::PortsFile {
            tool: "foreach_item".into(),
            date: String::new(),
            ports: vec![p],
        };
        return Ok(fuzzing_http::http::urls_depuis_ports(&pf));
    }
    if let Ok(ps) = serde_json::from_value::<Vec<tp_proto::PortOuvert>>(item.clone()) {
        let pf = tp_proto::PortsFile {
            tool: "foreach_item".into(),
            date: String::new(),
            ports: ps,
        };
        return Ok(fuzzing_http::http::urls_depuis_ports(&pf));
    }
    if let Ok(urls) = serde_json::from_value::<Vec<String>>(item) {
        return Ok(urls);
    }
    anyhow::bail!("format de cibles non reconnu : {}", fichier.display())
}

pub struct Params {
    pub urls: Vec<String>,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
}

pub struct Bilan {
    pub empreintes: Vec<Empreinte>,
    pub duree: Duration,
    pub interrompu: bool,
}

pub fn executer(
    params: Params,
    controle: &tp_common::Controle,
    events: &tp_common::Emitter,
) -> Bilan {
    let agent = web_crawler_agent(params.timeout);
    let out = tp_common::run_scan(
        params.urls,
        &tp_common::ScanConfig {
            tool: "fingerprint".into(),
            found_label: "empreintes".into(),
            threads: params.threads,
            timeout: params.timeout,
            delai: params.delai,
        },
        controle,
        events,
        move |url, _cfg| sonder(&agent, url),
        |e: &Empreinte| {
            let srv = if e.serveur.is_empty() {
                "-"
            } else {
                &e.serveur
            };
            events.hit(&format!("{} -> {} [{}] {}", e.url, e.code, srv, e.titre));
        },
    );
    Bilan {
        empreintes: out.resultats,
        duree: out.duree,
        interrompu: out.interrompu,
    }
}

/// Client HTTP préconfiguré (TLS permissif — labo auto-signé).
pub fn web_crawler_agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .disable_verification(true)
                .build(),
        )
        .user_agent("tp00-fingerprint/0.1")
        .build()
        .into()
}

/// Document de sortie.
pub fn fingerprint_file(empreintes: Vec<Empreinte>) -> FingerprintFile {
    FingerprintFile {
        tool: "fingerprint".into(),
        date: tp_common::etat::maintenant(),
        empreintes,
    }
}

pub fn lignes_sortie(empreintes: &[Empreinte]) -> Vec<String> {
    let mut v = vec![format!("# fingerprint : {} cible(s)", empreintes.len())];
    for e in empreintes {
        v.push(format!("\n== {} -> {}", e.url, e.code));
        if !e.serveur.is_empty() {
            v.push(format!("Server: {}", e.serveur));
        }
        if !e.titre.is_empty() {
            v.push(format!("Title : {}", e.titre));
        }
        if !e.redirection.is_empty() {
            v.push(format!("Location: {}", e.redirection));
        }
        v.extend(e.headers.iter().cloned());
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    fn serveur_test() -> (String, std::thread::JoinHandle<()>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            if let Ok((s, _)) = l.accept() {
                let mut r = BufReader::new(s.try_clone().unwrap());
                loop {
                    let mut ligne = String::new();
                    if r.read_line(&mut ligne).unwrap_or(0) == 0 || ligne == "\r\n" {
                        break;
                    }
                }
                let corps = "<html><head><title>Labo Test</title></head></html>";
                let rep = format!(
                    "HTTP/1.1 200 OK\r\nServer: labo/1.0\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corps}",
                    corps.len()
                );
                let mut s = s;
                let _ = s.write_all(rep.as_bytes());
            }
        });
        (format!("http://127.0.0.1:{port}/"), h)
    }

    #[test]
    fn sonder_extrait_status_server_titre() {
        let (url, h) = serveur_test();
        let a = web_crawler_agent(Duration::from_secs(3));
        let e = sonder(&a, &url).unwrap();
        h.join().unwrap();
        assert_eq!(e.code, 200);
        assert_eq!(e.serveur, "labo/1.0");
        assert_eq!(e.titre, "Labo Test");
        assert!(
            e.headers
                .iter()
                .any(|x| x.to_lowercase().starts_with("server:"))
        );
    }

    #[test]
    fn titre_insensible_casse() {
        assert_eq!(extraire_titre("<TITLE> X </TITLE>"), "X");
        assert_eq!(extraire_titre("pas de titre"), "");
    }
}
