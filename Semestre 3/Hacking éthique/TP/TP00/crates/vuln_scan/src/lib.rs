//! vuln_scan — détection de vulnérabilités par signatures de versions.
//!
//! Lit un document amont (fingerprint, port_scan, web_crawler, collecte),
//! extrait les couples (produit, version) et les compare à une base de
//! signatures JSON (`vulns.json`).

use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{Duration, Instant};
use tp_proto::{Vuln, VulnFile};

/// Signature de vulnérabilité : produit + contrainte de version.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Signature {
    pub produit: String,
    /// Version exacte (optionnel).
    #[serde(default)]
    pub version: String,
    /// Plage inclusive `[min, max]` (optionnel, bornes vides = infinies).
    #[serde(default)]
    pub version_min: String,
    #[serde(default)]
    pub version_max: String,
    /// Préfixe de version (ex: "1.3.").
    #[serde(default)]
    pub prefixe: String,
    pub vuln: String,
    #[serde(default)]
    pub cve: String,
    #[serde(default)]
    pub severite: String,
    #[serde(default)]
    pub refs: Vec<String>,
}

/// Ordre des sévérités pour `severite_min`.
pub fn rang_severite(s: &str) -> u8 {
    match s.to_lowercase().as_str() {
        "critical" => 4,
        "high" => 3,
        "medium" | "med" => 2,
        "low" => 1,
        _ => 0,
    }
}

/// Compare deux versions pointées : -1/0/1. Chaque groupe de chiffres
/// compte comme un composant ("4.7p1" → 4.7.1, "1.3.5rc2" → 1.3.5.2).
pub fn cmp_version(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    let nombres = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter(|t| !t.is_empty())
            .filter_map(|t| t.parse().ok())
            .collect()
    };
    let pa = nombres(a);
    let pb = nombres(b);
    for i in 0..pa.len().max(pb.len()) {
        let (x, y) = (
            pa.get(i).copied().unwrap_or(0),
            pb.get(i).copied().unwrap_or(0),
        );
        match x.cmp(&y) {
            Equal => continue,
            o => return o,
        }
    }
    Equal
}

/// Un service extrait du document amont.
#[derive(Clone, Debug)]
pub struct Service {
    pub cible: String,
    pub produit: String,
    pub version: String,
}

/// Charge les signatures depuis la base JSON.
pub fn charger_signatures(fichier: &Path) -> anyhow::Result<Vec<Signature>> {
    let brut = std::fs::read_to_string(fichier)
        .with_context(|| format!("base introuvable : {}", fichier.display()))?;
    serde_json::from_str(&brut).context("base de signatures invalide")
}

/// Extrait `produit version` d'une bannière/Server : "nginx/1.27.5",
/// "vsftpd 2.3.4", "OpenSSH_4.7p1", "ProFTPD 1.3.1 Server".
pub fn extraire_produit_version(brut: &str) -> Option<(String, String)> {
    extraire_produits_versions(brut).into_iter().next()
}

/// Toutes les paires (produit, version) d'un texte — une bannière peut
/// en contenir plusieurs ("SSH-2.0-OpenSSH_4.7p1" → ssh/2.0 et
/// openssh/4.7p1).
pub fn extraire_produits_versions(brut: &str) -> Vec<(String, String)> {
    // Produit sans '.' ni '/' (sinon "SSH-2.0-OpenSSH" serait pris
    // comme un seul produit) ; version = x.y(.z)*(suffixe alpha+chiffre)*.
    let re = regex::Regex::new(r"(?i)([a-z][a-z0-9_-]*)[ /_-](\d+\.\d+(?:\.\d+)*(?:[a-z]+\d*)*)")
        .unwrap();
    re.captures_iter(brut)
        .map(|c| (c[1].to_lowercase(), c[2].to_string()))
        .collect()
}

/// Extrait les services d'un document JSON amont (tolérant :
/// FingerprintFile, PortsFile, CrawlFile, collecte/foreach).
pub fn extraire_services(v: &serde_json::Value) -> Vec<Service> {
    let mut out = Vec::new();
    extraire_rec(v, &mut out);
    out
}

fn extraire_rec(v: &serde_json::Value, out: &mut Vec<Service>) {
    // collecte / foreach : descendre dans items.
    if let Some(items) = v.get("items").and_then(|x| x.as_array()) {
        for it in items {
            extraire_rec(it, out);
        }
    }
    if let Some(it) = v.get("item") {
        extraire_rec(it, out);
    }
    // fingerprint : empreintes[].serveur (+ url).
    if let Some(emps) = v.get("empreintes").and_then(|x| x.as_array()) {
        for e in emps {
            let url = e.get("url").and_then(|x| x.as_str()).unwrap_or("");
            for champ in ["serveur", "titre"] {
                if let Some(s) = e.get(champ).and_then(|x| x.as_str()) {
                    for (p, ver) in extraire_produits_versions(s) {
                        out.push(Service {
                            cible: url.to_string(),
                            produit: p,
                            version: ver,
                        });
                    }
                }
            }
        }
    }
    // port_scan : ports[].service / banniere.
    if let Some(ports) = v.get("ports").and_then(|x| x.as_array()) {
        for p in ports {
            let ip = p.get("ip").and_then(|x| x.as_str()).unwrap_or("");
            let port = p.get("port").and_then(|x| x.as_u64()).unwrap_or(0);
            let cible = format!("{ip}:{port}");
            let mut textes = Vec::new();
            for champ in ["banniere", "service", "nom"] {
                if let Some(s) = p.get(champ).and_then(|x| x.as_str())
                    && !s.is_empty()
                {
                    textes.push(s.to_string());
                }
            }
            for t in textes {
                for (prod, ver) in extraire_produits_versions(&t) {
                    out.push(Service {
                        cible: cible.clone(),
                        produit: prod,
                        version: ver,
                    });
                }
            }
        }
    }
}

/// Vrai si `service` correspond à la signature `sig`.
pub fn matche(sig: &Signature, produit: &str, version: &str) -> bool {
    if !produit.eq_ignore_ascii_case(&sig.produit) {
        return false;
    }
    if !sig.version.is_empty() && version != sig.version {
        return false;
    }
    if !sig.prefixe.is_empty() && !version.starts_with(&sig.prefixe) {
        return false;
    }
    if !sig.version_min.is_empty()
        && cmp_version(version, &sig.version_min) == std::cmp::Ordering::Less
    {
        return false;
    }
    if !sig.version_max.is_empty()
        && cmp_version(version, &sig.version_max) == std::cmp::Ordering::Greater
    {
        return false;
    }
    true
}

/// Détection : pour chaque service, toutes les signatures qui matchent.
pub fn detecter(services: &[Service], sigs: &[Signature], seuil: u8) -> Vec<Vuln> {
    let mut out = Vec::new();
    for s in services {
        for sig in sigs {
            if rang_severite(&sig.severite) < seuil {
                continue;
            }
            if matche(sig, &s.produit, &s.version) {
                out.push(Vuln {
                    cible: s.cible.clone(),
                    produit: s.produit.clone(),
                    version: s.version.clone(),
                    vuln: sig.vuln.clone(),
                    cve: sig.cve.clone(),
                    severite: sig.severite.clone(),
                    refs: sig.refs.clone(),
                });
            }
        }
    }
    out
}

pub struct Bilan {
    pub services: usize,
    pub vulns: Vec<Vuln>,
    pub duree: Duration,
}

/// Pipeline complet : documents amont → findings (sources fusionnées).
pub fn executer(
    docs: &[serde_json::Value],
    sigs: &[Signature],
    severite_min: &str,
    events: &tp_common::Emitter,
) -> Bilan {
    let debut = Instant::now();
    let services: Vec<Service> = docs.iter().flat_map(extraire_services).collect();
    events.println(&format!(
        "[*] vuln_scan : {} service(s) identifié(s)",
        services.len()
    ));
    let vulns = detecter(&services, sigs, rang_severite(severite_min));
    for v in &vulns {
        events.hit(&format!(
            "{} {} {} — {} [{}]",
            v.cible, v.produit, v.version, v.vuln, v.severite
        ));
    }
    Bilan {
        services: services.len(),
        vulns,
        duree: debut.elapsed(),
    }
}

/// Document de sortie.
pub fn vuln_file(tool: &str, vulns: Vec<Vuln>) -> VulnFile {
    VulnFile {
        tool: tool.into(),
        date: tp_common::etat::maintenant(),
        vulns,
    }
}

pub fn lignes_sortie(vulns: &[Vuln]) -> Vec<String> {
    let mut v = vec![format!("# vulns : {} finding(s)", vulns.len())];
    for f in vulns {
        v.push(format!(
            "{}\t{} {}\t{}\t{}\t{}",
            f.cible, f.produit, f.version, f.vuln, f.cve, f.severite
        ));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmp_version_basique() {
        use std::cmp::Ordering::*;
        assert_eq!(cmp_version("2.3.4", "2.3.4"), Equal);
        assert_eq!(cmp_version("2.3.4", "2.4.0"), Less);
        assert_eq!(cmp_version("4.7p1", "4.7.1"), Equal);
        assert_eq!(cmp_version("1.3.5", "1.3.4"), Greater);
    }

    #[test]
    fn extraction_services_fingerprint() {
        let doc = serde_json::json!({
            "tool": "fingerprint",
            "empreintes": [{
                "url": "http://10.0.0.5/",
                "code": 200,
                "serveur": "Apache/2.2.8 (Ubuntu)",
                "titre": "Metasploitable",
                "headers": []
            }]
        });
        let svcs = extraire_services(&doc);
        assert_eq!(svcs[0].produit, "apache");
        assert_eq!(svcs[0].version, "2.2.8");
    }

    #[test]
    fn detection_vsftpd_backdoor() {
        let sigs = vec![Signature {
            produit: "vsftpd".into(),
            version: "2.3.4".into(),
            version_min: String::new(),
            version_max: String::new(),
            prefixe: String::new(),
            vuln: "backdoor smiley".into(),
            cve: "".into(),
            severite: "critical".into(),
            refs: vec!["exploits/vsftpd-backdoor.sh".into()],
        }];
        let svcs = vec![
            Service {
                cible: "10.0.0.5:21".into(),
                produit: "vsftpd".into(),
                version: "2.3.4".into(),
            },
            Service {
                cible: "10.0.0.5:22".into(),
                produit: "openssh".into(),
                version: "4.7p1".into(),
            },
        ];
        let v = detecter(&svcs, &sigs, 0);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].vuln, "backdoor smiley");
        assert_eq!(v[0].severite, "critical");
    }

    #[test]
    fn plage_et_seuil() {
        let sigs = vec![Signature {
            produit: "apache".into(),
            version: String::new(),
            version_min: "2.2.0".into(),
            version_max: "2.2.8".into(),
            prefixe: String::new(),
            vuln: "apache ancien".into(),
            cve: "CVE-X".into(),
            severite: "low".into(),
            refs: vec![],
        }];
        let svcs = vec![Service {
            cible: "h".into(),
            produit: "apache".into(),
            version: "2.2.3".into(),
        }];
        assert_eq!(detecter(&svcs, &sigs, 0).len(), 1);
        // Seuil medium → filtré (low < medium).
        assert_eq!(detecter(&svcs, &sigs, 2).len(), 0);
    }
}
