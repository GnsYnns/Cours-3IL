//! web_crawler — extraction de liens depuis une page de départ.
//!
//! `extraire_liens` parse les `href`/`src` et normalise en URLs absolues
//! même-origine. `executer` fait un GET par page (pool `run_scan`),
//! profondeur 0 = page seule, 1 = page + liens directs.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Une page visitée.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Page {
    pub url: String,
    pub code: u16,
    pub taille: u64,
}

/// Document de sortie `web_crawler` (branchable sur `sortie` / `filtre`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrawlFile {
    pub tool: String,
    pub date: String,
    pub url: String,
    pub pages: Vec<Page>,
    /// Tous les liens découverts (dédupliqués).
    pub liens: Vec<String>,
}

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
        .user_agent("tp00-web_crawler/0.1")
        .build()
        .into()
}

/// Origine d'une URL (`scheme://hôte[:port]`).
fn origine(url: &str) -> Option<String> {
    let apres = url.split("://").nth(1)?;
    let hote = apres.split('/').next()?;
    let scheme = url.split("://").next()?;
    Some(format!("{scheme}://{hote}"))
}

/// Résout `href` (relatif ou absolu) en URL absolue par rapport à `base`.
fn resoudre(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty()
        || href.starts_with('#')
        || href.starts_with("javascript:")
        || href.starts_with("mailto:")
        || href.starts_with("tel:")
    {
        return None;
    }
    if href.starts_with("http://") || href.starts_with("https://") {
        return Some(href.to_string());
    }
    let orig = origine(base)?;
    if href.starts_with("//") {
        let scheme = base.split(':').next()?;
        return Some(format!("{scheme}:{href}"));
    }
    if href.starts_with('/') {
        return Some(format!("{orig}{href}"));
    }
    // Relatif : répertoire de la page courante.
    let dir = base.rsplit_once('/').map(|(d, _)| d).unwrap_or(base);
    Some(format!("{dir}/{href}"))
}

/// Extrait les liens `href`/`src` d'une page HTML (même origine seulement,
/// normalisés, dédupliqués, fragments retirés).
pub fn extraire_liens(html: &str, base: &str) -> Vec<String> {
    let orig = match origine(base) {
        Some(o) => o,
        None => return Vec::new(),
    };
    let re = regex::Regex::new(r#"(?:href|src)\s*=\s*["']([^"']+)["']"#).unwrap();
    let mut vus = std::collections::HashSet::new();
    let mut out = Vec::new();
    for c in re.captures_iter(html) {
        let Some(u) = resoudre(base, &c[1]) else {
            continue;
        };
        // Même origine uniquement ; sans fragment.
        let u = u.split('#').next().unwrap_or(&u).to_string();
        if u.starts_with(&orig) && vus.insert(u.clone()) {
            out.push(u);
        }
    }
    out
}

pub struct Params {
    pub url: String,
    /// 0 = page seule, 1 = + liens directs.
    pub profondeur: u32,
    pub max_pages: usize,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
}

pub struct Bilan {
    pub pages: Vec<Page>,
    pub liens: Vec<String>,
    pub duree: Duration,
    pub interrompu: bool,
}

/// GET d'une page : `Some((page, html))` si la requête aboutit.
fn visiter(agent: &ureq::Agent, url: &str) -> Option<(Page, String)> {
    let mut rep = agent.get(url).header("Connection", "close").call().ok()?;
    let code = rep.status().as_u16();
    let corps = rep.body_mut().read_to_string().ok()?;
    let taille = corps.len() as u64;
    Some((
        Page {
            url: url.to_string(),
            code,
            taille,
        },
        corps,
    ))
}

/// Crawl : page de départ puis (profondeur ≥ 1) les liens découverts.
pub fn executer(
    params: Params,
    controle: &tp_common::Controle,
    events: &tp_common::Emitter,
) -> anyhow::Result<Bilan> {
    let debut = Instant::now();
    let agent = agent(params.timeout);

    // Page de départ.
    let Some((page0, html0)) = visiter(&agent, &params.url) else {
        anyhow::bail!("GET {} impossible", params.url);
    };
    events.hit(&format!("{} -> {}", page0.url, page0.code));
    let mut liens = extraire_liens(&html0, &params.url);
    let mut pages = vec![page0];

    if params.profondeur > 0 && !liens.is_empty() {
        liens.truncate(params.max_pages.saturating_sub(1));
        let agent = &agent;
        let nouveaux = Mutex::new(Vec::<String>::new());
        let out = tp_common::run_scan(
            liens.clone(),
            &tp_common::ScanConfig {
                tool: "web_crawler".into(),
                found_label: "pages".into(),
                threads: params.threads,
                timeout: params.timeout,
                delai: params.delai,
            },
            controle,
            events,
            |url, _cfg| {
                let (p, html) = visiter(agent, url)?;
                // Profondeur 1 : on note aussi les liens de ces pages.
                nouveaux.lock().unwrap().extend(extraire_liens(&html, url));
                Some(p)
            },
            |p: &Page| {
                events.hit(&format!("{} -> {}", p.url, p.code));
            },
        );
        pages.extend(out.resultats);
        for l in nouveaux.into_inner().unwrap() {
            if !liens.contains(&l) {
                liens.push(l);
            }
        }
        liens.dedup();
        return Ok(Bilan {
            pages,
            liens,
            duree: debut.elapsed(),
            interrompu: out.interrompu,
        });
    }

    Ok(Bilan {
        pages,
        liens,
        duree: debut.elapsed(),
        interrompu: controle.doit_stop(),
    })
}

/// Document de sortie.
pub fn crawl_file(url: &str, pages: Vec<Page>, liens: Vec<String>) -> CrawlFile {
    CrawlFile {
        tool: "web_crawler".into(),
        date: tp_common::etat::maintenant(),
        url: url.to_string(),
        pages,
        liens,
    }
}

pub fn lignes_sortie(url: &str, pages: &[Page], liens: &[String]) -> Vec<String> {
    let mut v = vec![
        format!("# web_crawler {url}"),
        format!("# {} page(s), {} lien(s)", pages.len(), liens.len()),
        String::new(),
        "## pages".into(),
    ];
    for p in pages {
        v.push(format!("{}\t{}\t{} o", p.code, p.url, p.taille));
    }
    v.push(String::new());
    v.push("## liens".into());
    v.extend(liens.iter().cloned());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extraire_liens_normalise() {
        let html = r##"
            <a href="/login">l</a>
            <a href="admin/panel.html">r</a>
            <a href="https://autre.tld/x">ext</a>
            <a href="#frag">f</a>
            <a href="javascript:void(0)">j</a>
            <img src="img/logo.png">
            <a href="http://ex.test/meme#ancre">dup</a>
            <a href="http://ex.test/meme">dup2</a>
        "##;
        let l = extraire_liens(html, "http://ex.test/index.html");
        assert_eq!(
            l,
            vec![
                "http://ex.test/login",
                "http://ex.test/admin/panel.html",
                "http://ex.test/img/logo.png",
                "http://ex.test/meme",
            ]
        );
    }

    #[test]
    fn resoudre_relatif_et_scheme() {
        assert_eq!(
            resoudre("http://a.test/x/y", "z.html"),
            Some("http://a.test/x/z.html".into())
        );
        assert_eq!(
            resoudre("https://a.test/x", "//cdn.test/lib.js"),
            Some("https://cdn.test/lib.js".into())
        );
        assert_eq!(resoudre("http://a.test/", "mailto:a@b.c"), None);
    }
}
