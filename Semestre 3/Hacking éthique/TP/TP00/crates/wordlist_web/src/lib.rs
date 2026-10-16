//! wordlist_web — génère une wordlist en crawlant un site (inspiré CeWL).
//!
//! Récupère les pages (profondeur 0/1 via les liens `web_crawler`),
//! extrait les mots uniques du texte visible (≥ `min_len`, triés par
//! fréquence) et optionnellement les e-mails. La sortie texte est une
//! wordlist directement utilisable (un mot par ligne).

use anyhow::Context;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tp_proto::WordlistFile;

/// Pages max visitées au total (borne de sécurité).
const MAX_PAGES: usize = 50;

/// Retire scripts/styles/balises et décode les entités courantes.
fn html_texte(html: &str) -> String {
    let bloc =
        regex::Regex::new(r"(?is)<script[^>]*>.*?</script>|<style[^>]*>.*?</style>").unwrap();
    let t = bloc.replace_all(html, " ");
    let tags = regex::Regex::new(r"<[^>]+>").unwrap();
    let t = tags.replace_all(&t, " ");
    t.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

/// Extrait les mots d'un HTML : tokens alphanumériques ≥ `min_len`,
/// minuscules, dédupliqués, triés par fréquence décroissante.
pub fn extraire_mots(html: &str, min_len: usize) -> Vec<String> {
    let mut freq: HashMap<String, u32> = HashMap::new();
    for brut in html_texte(html).split(|c: char| !c.is_alphanumeric()) {
        let mot = brut.to_lowercase();
        if mot.chars().count() >= min_len {
            *freq.entry(mot).or_default() += 1;
        }
    }
    let mut v: Vec<(String, u32)> = freq.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.into_iter().map(|(m, _)| m).collect()
}

/// Extrait les adresses e-mail d'un HTML (texte + mailto).
pub fn extraire_emails(html: &str) -> Vec<String> {
    let re = regex::Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap();
    let mut vus = HashSet::new();
    re.find_iter(html)
        .map(|m| m.as_str().to_lowercase())
        .filter(|m| vus.insert(m.clone()))
        .collect()
}

/// Extrait les URLs d'un document amont (tolérant : crawler, fingerprint,
/// variable, liste brute, foreach_item, collecte).
pub fn extraire_urls(v: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    urls_rec(v, &mut out);
    let mut vus = HashSet::new();
    out.retain(|u| vus.insert(u.clone()));
    out
}

fn urls_rec(v: &serde_json::Value, out: &mut Vec<String>) {
    let ok = |u: &str| u.starts_with("http://") || u.starts_with("https://");
    if let Some(items) = v.get("items").and_then(|x| x.as_array()) {
        for it in items {
            urls_rec(it, out);
        }
    }
    if let Some(it) = v.get("item") {
        urls_rec(it, out);
    }
    if let Some(u) = v.get("url").and_then(|x| x.as_str())
        && ok(u)
    {
        out.push(u.to_string());
    }
    if let Some(liens) = v.get("liens").and_then(|x| x.as_array()) {
        for l in liens.iter().filter_map(|x| x.as_str()) {
            if ok(l) {
                out.push(l.to_string());
            }
        }
    }
    if let Some(pages) = v.get("pages").and_then(|x| x.as_array()) {
        for p in pages {
            if let Some(u) = p.get("url").and_then(|x| x.as_str())
                && ok(u)
            {
                out.push(u.to_string());
            }
        }
    }
    if let Some(val) = v.get("value").and_then(|x| x.as_str())
        && ok(val)
    {
        out.push(val.to_string());
    }
    if let Some(u) = v.as_str()
        && ok(u)
    {
        out.push(u.to_string());
    }
}

pub struct Params {
    /// URLs de départ.
    pub urls: Vec<String>,
    /// 0 = pages données, 1 = + liens directs.
    pub profondeur: u32,
    pub min_len: usize,
    pub emails: bool,
    pub max: usize,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
}

pub struct Bilan {
    pub mots: Vec<String>,
    pub emails: Vec<String>,
    pub pages: usize,
    pub duree: Duration,
    pub interrompu: bool,
}

/// GET d'une page, renvoie `(url, html)`.
fn visiter(agent: &ureq::Agent, url: &str) -> Option<(String, String)> {
    let mut rep = agent.get(url).header("Connection", "close").call().ok()?;
    let corps = rep.body_mut().read_to_string().ok()?;
    Some((url.to_string(), corps))
}

/// Crawl borné + extraction des mots sur toutes les pages récupérées.
pub fn executer(
    params: Params,
    controle: &tp_common::Controle,
    events: &tp_common::Emitter,
) -> Bilan {
    let debut = Instant::now();
    let agent = web_crawler::agent(params.timeout);
    let corps_pages = Mutex::new(Vec::<(String, String)>::new());
    let a_visiter = params.urls.iter().take(MAX_PAGES).cloned().collect();
    let cfg = tp_common::ScanConfig {
        tool: "wordlist_web".into(),
        found_label: "pages".into(),
        threads: params.threads,
        timeout: params.timeout,
        delai: params.delai,
    };

    let mut out = tp_common::run_scan(
        a_visiter,
        &cfg,
        controle,
        events,
        |u, _cfg| visiter(&agent, u),
        |(u, _corps)| {
            events.hit(&format!("{u} récupérée"));
        },
    );
    corps_pages
        .lock()
        .unwrap()
        .extend(out.resultats.iter().cloned());

    // Profondeur 1 : liens des pages récupérées, bornés.
    if params.profondeur > 0 && !out.interrompu {
        let mut liens = Vec::new();
        let mut vus: HashSet<String> = params.urls.iter().cloned().collect();
        for (u, html) in corps_pages.lock().unwrap().iter() {
            for l in web_crawler::extraire_liens(html, u) {
                if vus.insert(l.clone()) {
                    liens.push(l);
                }
            }
        }
        liens.truncate(MAX_PAGES.saturating_sub(corps_pages.lock().unwrap().len()));
        if !liens.is_empty() {
            let out2 = tp_common::run_scan(
                liens,
                &cfg,
                controle,
                events,
                |u, _cfg| visiter(&agent, u),
                |(u, _corps)| {
                    events.hit(&format!("{u} récupérée"));
                },
            );
            out.interrompu |= out2.interrompu;
            corps_pages.lock().unwrap().extend(out2.resultats);
        }
    }

    let pages = corps_pages.lock().unwrap();
    let mut freq: HashMap<String, u32> = HashMap::new();
    let mut emails = Vec::new();
    let mut vus_emails = HashSet::new();
    for (_u, html) in pages.iter() {
        for m in extraire_mots(html, params.min_len) {
            *freq.entry(m).or_default() += 1;
        }
        if params.emails {
            for e in extraire_emails(html) {
                if vus_emails.insert(e.clone()) {
                    emails.push(e);
                }
            }
        }
    }
    let mut v: Vec<(String, u32)> = freq.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mots: Vec<String> = v.into_iter().take(params.max).map(|(m, _)| m).collect();

    Bilan {
        mots,
        emails,
        pages: pages.len(),
        duree: debut.elapsed(),
        interrompu: out.interrompu,
    }
}

/// Document JSON de sortie (port `wordlist`).
pub fn wordlist_file(source: &str, mots: Vec<String>, emails: Vec<String>) -> WordlistFile {
    WordlistFile {
        tool: "wordlist_web".into(),
        date: tp_common::etat::maintenant(),
        source: source.to_string(),
        mots,
        emails,
    }
}

/// Sortie texte : un mot par ligne (wordlist réutilisable telle quelle).
pub fn lignes_sortie(mots: &[String], emails: &[String]) -> Vec<String> {
    let mut v = Vec::with_capacity(mots.len() + emails.len() + 1);
    v.extend(mots.iter().cloned());
    for e in emails {
        v.push(format!("# email {e}"));
    }
    v
}

/// Lit les URLs depuis un fichier JSON amont.
pub fn lire_urls_json(fichier: &std::path::Path) -> anyhow::Result<Vec<String>> {
    let brut = std::fs::read_to_string(fichier)
        .with_context(|| format!("entrée illisible : {}", fichier.display()))?;
    let v: serde_json::Value = serde_json::from_str(&brut).context("JSON amont invalide")?;
    Ok(extraire_urls(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extraire_mots_filtre_et_trie() {
        let html = r#"<html><style>.x{color:red}</style><body>
            <h1>Bienvenue</h1><p>Admin admin admin, Lounge lounge, password?</p>
            <script>var password = 1;</script></body></html>"#;
        let m = extraire_mots(html, 4);
        assert_eq!(m[0], "admin"); // fréquence d'abord
        assert!(m.contains(&"lounge".to_string()));
        assert!(m.contains(&"password".to_string()));
        assert!(!m.contains(&"var".to_string())); // < min_len
    }

    #[test]
    fn extraire_emails_dedup() {
        let html = r#"Contact <a href="mailto:Admin@Site.fr">admin@site.fr</a> bob@x.io"#;
        let e = extraire_emails(html);
        assert_eq!(e.len(), 2);
        assert!(e.contains(&"admin@site.fr".to_string()));
    }

    #[test]
    fn extraire_urls_crawl_variable() {
        let v = serde_json::json!({"value": "http://a/", "type": "url"});
        assert_eq!(extraire_urls(&v), vec!["http://a/".to_string()]);
        let c = serde_json::json!({"pages":[{"url":"http://a/"},{"url":"http://a/x"}]});
        assert!(extraire_urls(&c).contains(&"http://a/x".to_string()));
    }

    #[test]
    fn html_texte_retire_scripts() {
        let t = html_texte("<p>ok</p><script>motcache</script>");
        assert!(t.contains("ok"));
        assert!(!t.contains("motcache"));
    }
}
