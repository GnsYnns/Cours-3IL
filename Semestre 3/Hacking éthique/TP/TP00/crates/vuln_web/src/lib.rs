//! vuln_web — sondes de vulnérabilités web actives (labo).
//!
//! Pour chaque URL : SQLi (`'` → erreurs SQL), LFI (`../../etc/passwd` →
//! `root:x:`), XSS réfléchi (marqueur `<tp9k>`). Sondes uniquement sur les
//! URLs fournies en amont — périmètre labo.

use anyhow::Context;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tp_proto::{Vuln, VulnFile};

/// Client HTTP préconfiguré (TLS permissif — labo auto-signé).
pub fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .disable_verification(true)
                .build(),
        )
        .user_agent("tp00-vuln_web/0.1")
        .build()
        .into()
}

/// Marqueurs de réponse révélateurs.
const MARQUEURS_SQLI: &[&str] = &[
    "sql syntax",
    "mysql_",
    "sqlite",
    "ora-",
    "pg_query",
    "sqlstate",
    "unclosed quotation",
    "odbc",
    "you have an error in your sql",
];
const MARQUEUR_LFI: &str = "root:x:";
const MARQUEUR_XSS: &str = "<tp9k>";

/// Types de sondes disponibles.
pub const TYPES: &[&str] = &["sqli", "lfi", "xss"];

/// Noms de paramètres essayés quand l'URL n'a pas de query.
const PARAMS_DEFAUT: &[&str] = &["id", "page", "file", "q", "search", "cat"];

/// Extrait les URLs d'un document amont (tolérant : CrawlFile, FuzzFile,
/// PortsFile, liste brute, foreach_item, collecte).
pub fn extraire_urls(v: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    urls_rec(v, &mut out);
    let mut vus = HashSet::new();
    out.retain(|u| vus.insert(u.clone()));
    out
}

fn urls_rec(v: &serde_json::Value, out: &mut Vec<String>) {
    if let Some(items) = v.get("items").and_then(|x| x.as_array()) {
        for it in items {
            urls_rec(it, out);
        }
    }
    if let Some(it) = v.get("item") {
        urls_rec(it, out);
    }
    if let Some(u) = v.get("url").and_then(|x| x.as_str())
        && (u.starts_with("http://") || u.starts_with("https://"))
    {
        out.push(u.to_string());
    }
    if let Some(liens) = v.get("liens").and_then(|x| x.as_array()) {
        for l in liens.iter().filter_map(|x| x.as_str()) {
            out.push(l.to_string());
        }
    }
    if let Some(pages) = v.get("pages").and_then(|x| x.as_array()) {
        for p in pages {
            if let Some(u) = p.get("url").and_then(|x| x.as_str()) {
                out.push(u.to_string());
            }
        }
    }
    // fuzzing : url de base + resultats[].chemin
    if let Some(base) = v.get("url").and_then(|x| x.as_str())
        && let Some(res) = v.get("resultats").and_then(|x| x.as_array())
    {
        let base = base.trim_end_matches('/');
        for r in res {
            if let Some(c) = r.get("chemin").and_then(|x| x.as_str()) {
                out.push(format!("{base}/{}", c.trim_start_matches('/')));
            }
        }
    }
    // port_scan → URLs http.
    if let Some(ports) = v.get("ports").and_then(|x| x.as_array()) {
        let mut pf_ports = Vec::new();
        for p in ports {
            if let Ok(po) = serde_json::from_value::<tp_proto::PortOuvert>(p.clone()) {
                pf_ports.push(po);
            }
        }
        if !pf_ports.is_empty() {
            let pf = tp_proto::PortsFile {
                tool: "amont".into(),
                date: String::new(),
                ports: pf_ports,
            };
            out.extend(fuzzing_http::http::urls_depuis_ports(&pf));
        }
    }
    // Liste brute de chaînes.
    if let Some(arr) = v.as_array() {
        for s in arr.iter().filter_map(|x| x.as_str()) {
            if s.starts_with("http://") || s.starts_with("https://") {
                out.push(s.to_string());
            }
        }
    }
}

/// Construit les URLs sondées : pour chaque param existant + les noms
/// usuels si l'URL n'a pas de query.
fn urls_sondees(url: &str, charge: &str) -> Vec<String> {
    let Some((base, query)) = url.split_once('?') else {
        // Pas de query : paramètres usuels (en query, pas en chemin).
        return PARAMS_DEFAUT
            .iter()
            .map(|p| format!("{url}?{p}={charge}"))
            .collect();
    };
    let mut out = Vec::new();
    for kv in query.split('&') {
        let (k, _v) = kv.split_once('=').unwrap_or((kv, ""));
        if !k.is_empty() {
            out.push(format!("{base}?{k}={charge}"));
        }
    }
    out
}

/// Charge utile par type de sonde.
fn charge_utile(ty: &str) -> &'static str {
    match ty {
        "sqli" => "%27",
        "lfi" => "..%2F..%2F..%2F..%2Fetc%2Fpasswd",
        _ => "%3Ctp9k%3E",
    }
}

/// Détecte la sonde dans un corps de réponse.
fn detecte(ty: &str, corps: &str) -> Option<String> {
    let bas = corps.to_lowercase();
    match ty {
        "sqli" => MARQUEURS_SQLI
            .iter()
            .find(|m| bas.contains(*m))
            .map(|m| format!("marqueur SQL '{m}'")),
        "lfi" => bas
            .contains(MARQUEUR_LFI)
            .then(|| "contenu /etc/passwd".to_string()),
        "xss" => corps
            .contains(MARQUEUR_XSS)
            .then(|| "marqueur réfléchi".to_string()),
        _ => None,
    }
}

fn severite(ty: &str) -> &'static str {
    match ty {
        "sqli" => "high",
        "lfi" => "high",
        _ => "medium",
    }
}

pub struct Params {
    pub urls: Vec<String>,
    /// Types de sondes actives (sqli, lfi, xss).
    pub types: Vec<String>,
    pub max_urls: usize,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
}

pub struct Bilan {
    pub vulns: Vec<Vuln>,
    pub duree: Duration,
    pub interrompu: bool,
}

/// GET de la page, renvoie le corps.
fn get_corps(agent: &ureq::Agent, url: &str) -> Option<String> {
    let mut rep = agent.get(url).header("Connection", "close").call().ok()?;
    rep.body_mut().read_to_string().ok()
}

/// Exécute les sondes sur les URLs (pool `run_scan`).
pub fn executer(
    params: Params,
    controle: &tp_common::Controle,
    events: &tp_common::Emitter,
) -> Bilan {
    let debut = Instant::now();
    let agent = agent(params.timeout);

    // Tâches : (url_sondée, type, url_origine).
    let mut taches = Vec::new();
    let mut vues = HashSet::new();
    for url in params.urls.iter().take(params.max_urls) {
        for ty in &params.types {
            for u in urls_sondees(url, charge_utile(ty)) {
                if vues.insert(u.clone()) {
                    taches.push((u, ty.clone(), url.clone()));
                }
            }
        }
    }
    events.println(&format!(
        "[*] vuln_web : {} sonde(s) sur {} url(s)",
        taches.len(),
        params.urls.len().min(params.max_urls)
    ));

    let trouvees = Mutex::new(Vec::<Vuln>::new());
    let out = tp_common::run_scan(
        taches,
        &tp_common::ScanConfig {
            tool: "vuln_web".into(),
            found_label: "vulns".into(),
            threads: params.threads,
            timeout: params.timeout,
            delai: params.delai,
        },
        controle,
        events,
        |(u, ty, _orig), _cfg| {
            let corps = get_corps(&agent, u)?;
            detecte(ty, &corps).map(|preuve| (u.clone(), ty.clone(), corps, preuve))
        },
        |(u, ty, _corps, preuve)| {
            events.hit(&format!("{u} — {ty} ({preuve})"));
            trouvees.lock().unwrap().push(Vuln {
                cible: u.clone(),
                produit: "web".into(),
                version: String::new(),
                vuln: ty.clone(),
                cve: String::new(),
                severite: severite(ty).into(),
                refs: vec![preuve.clone()],
            });
        },
    );

    Bilan {
        vulns: trouvees.into_inner().unwrap(),
        duree: debut.elapsed(),
        interrompu: out.interrompu,
    }
}

/// Document de sortie.
pub fn vuln_file(vulns: Vec<Vuln>) -> VulnFile {
    VulnFile {
        tool: "vuln_web".into(),
        date: tp_common::etat::maintenant(),
        vulns,
    }
}

pub fn lignes_sortie(vulns: &[Vuln]) -> Vec<String> {
    let mut v = vec![format!("# vuln_web : {} finding(s)", vulns.len())];
    for f in vulns {
        let preuve = f.refs.first().cloned().unwrap_or_default();
        v.push(format!(
            "{}\t{}\t{}\t{}",
            f.cible, f.vuln, f.severite, preuve
        ));
    }
    v
}

/// Lit les URLs depuis un fichier JSON amont.
pub fn lire_urls_json(fichier: &Path) -> anyhow::Result<Vec<String>> {
    let brut = std::fs::read_to_string(fichier)
        .with_context(|| format!("entrée illisible : {}", fichier.display()))?;
    let v: serde_json::Value = serde_json::from_str(&brut).context("JSON amont invalide")?;
    Ok(extraire_urls(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extraire_urls_depuis_crawl_et_fuzz() {
        let crawl = serde_json::json!({
            "tool": "web_crawler", "url": "http://a/",
            "pages": [{"url": "http://a/"}],
            "liens": ["http://a/x?p=1"]
        });
        assert_eq!(
            extraire_urls(&crawl),
            vec!["http://a/".to_string(), "http://a/x?p=1".to_string()]
        );
        let fuzz = serde_json::json!({
            "tool": "fuzzing_http", "url": "http://a/",
            "resultats": [{"chemin": "/admin", "code": 200, "taille": 1}]
        });
        assert!(extraire_urls(&fuzz).contains(&"http://a/admin".to_string()));
    }

    #[test]
    fn urls_sondees_params_et_defaut() {
        let v = urls_sondees("http://a/p?id=1&x=2", "%27");
        assert!(v.contains(&"http://a/p?id=%27".to_string()));
        assert!(v.contains(&"http://a/p?x=%27".to_string()));
        let v2 = urls_sondees("http://a/p", "%27");
        assert!(v2.contains(&"http://a/p?id=%27".to_string()));
        assert!(v2.contains(&"http://a/p?page=%27".to_string()));
        let v3 = urls_sondees("http://a/", "%27");
        assert!(v3.contains(&"http://a/?id=%27".to_string()));
    }

    #[test]
    fn detecte_marqueurs() {
        assert!(detecte("sqli", "You have an error in your SQL syntax").is_some());
        assert!(detecte("lfi", "root:x:0:0:root:/root:/bin/sh").is_some());
        assert!(detecte("xss", "<b><tp9k></b>").is_some());
        assert!(detecte("sqli", "page normale").is_none());
    }
}
