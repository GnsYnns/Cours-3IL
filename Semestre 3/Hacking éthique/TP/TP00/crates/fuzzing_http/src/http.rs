//! Requêtes HTTP, parsing d'URL, codes et construction de chemins.

use anyhow::{Context, bail};
use std::time::Duration;
use tp_proto::{Chemin, PortsFile};

pub const USER_AGENT: &str = "TP03-fuzzer/1.0";

/// Cible découpée : scheme, host, port, chemin de base (terminé par '/').
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cible {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub base: String,
}

impl Cible {
    /// URL de base normalisée : "scheme://host:port/base/".
    pub fn url_base(&self) -> String {
        format!("{}://{}:{}{}", self.scheme, self.host, self.port, self.base)
    }
}

/// Découpe une URL en Cible. Ajoute "http://" si pas de scheme.
/// Exige http ou https (comme le Python).
pub fn parser_cible(url: &str) -> anyhow::Result<Cible> {
    let url = if url.contains("://") {
        url.to_string()
    } else {
        format!("http://{url}")
    };
    let u = url::Url::parse(&url).with_context(|| format!("URL invalide : {url}"))?;
    if u.scheme() != "http" && u.scheme() != "https" {
        bail!("URL invalide : {url} (scheme http/https requis)");
    }
    let host = u
        .host_str()
        .with_context(|| format!("URL invalide : {url} (hôte manquant)"))?
        .to_string();
    let port = u
        .port()
        .unwrap_or(if u.scheme() == "https" { 443 } else { 80 });
    let mut base = u.path().to_string();
    if base.is_empty() {
        base = "/".into();
    }
    if !base.ends_with('/') {
        base.push('/');
    }
    Ok(Cible {
        scheme: u.scheme().to_string(),
        host,
        port,
        base,
    })
}

/// Parse une spec de codes : '200,301,500' ou plages '200-399'.
pub fn parser_codes(spec: &str) -> anyhow::Result<std::collections::BTreeSet<u16>> {
    let mut codes = std::collections::BTreeSet::new();
    for morceau in spec.split(',') {
        let m = morceau.trim();
        if m.is_empty() {
            continue;
        }
        if let Some((d, f)) = m.split_once('-') {
            let debut: u16 = d
                .trim()
                .parse()
                .with_context(|| format!("code invalide : '{m}'"))?;
            let fin: u16 = f
                .trim()
                .parse()
                .with_context(|| format!("code invalide : '{m}'"))?;
            codes.extend(debut..=fin);
        } else {
            codes.insert(
                m.parse::<u16>()
                    .with_context(|| format!("code invalide : '{m}'"))?,
            );
        }
    }
    if codes.is_empty() {
        bail!("spec de codes vide");
    }
    if !codes.iter().all(|&c| (100..=599).contains(&c)) {
        bail!("codes HTTP hors plage 100-599");
    }
    Ok(codes)
}

/// Génère les chemins depuis une wordlist : chaque mot + mot.ext pour
/// chaque extension (sauf si le mot contient déjà un point).
pub fn construire_chemins(
    wordlist: &std::path::Path,
    extensions: &[String],
) -> anyhow::Result<Vec<String>> {
    let contenu = std::fs::read_to_string(wordlist)
        .with_context(|| format!("wordlist introuvable : {}", wordlist.display()))?;
    let mots: Vec<String> = contenu.lines().map(String::from).collect();
    Ok(chemins_depuis_mots(&mots, extensions))
}

/// Variante mémoire de `construire_chemins` (wordlist générée en amont).
pub fn chemins_depuis_mots(mots: &[String], extensions: &[String]) -> Vec<String> {
    let mut chemins = Vec::new();
    for ligne in mots {
        let mot = ligne.trim().trim_start_matches('/');
        if mot.is_empty() || mot.starts_with('#') {
            continue;
        }
        chemins.push(mot.to_string());
        if !mot.contains('.') {
            for ext in extensions {
                let e = ext.trim().trim_start_matches('.');
                if !e.is_empty() {
                    chemins.push(format!("{mot}.{e}"));
                }
            }
        }
    }
    chemins
}

/// Convertit un fichier JSON de port_scan en liste d'URLs à fuzzer.
/// Ports 443/8443 → https, sinon http. Dédupliqué, ordre conservé.
pub fn urls_depuis_ports(pf: &PortsFile) -> Vec<String> {
    let mut vus = std::collections::HashSet::new();
    let mut urls = Vec::new();
    for p in &pf.ports {
        let scheme = if p.port == 443 || p.port == 8443 {
            "https"
        } else {
            "http"
        };
        let url = format!("{scheme}://{}:{}/", p.ip, p.port);
        if vus.insert(url.clone()) {
            urls.push(url);
        }
    }
    urls
}

/// Client HTTP préconfiguré : TLS permissif (labo à certificats
/// auto-signés), pas d'erreur sur les codes non-2xx, Connection: close.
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
        .user_agent(USER_AGENT)
        .build()
        .into()
}

/// GET d'un chemin sur la cible. `Some(Chemin)` si la requête aboutit
/// (quel que soit le code HTTP — le filtrage se fait à l'appelant),
/// `None` en cas d'erreur réseau.
pub fn requete(agent: &ureq::Agent, cible: &Cible, chemin: &str) -> Option<Chemin> {
    let url = format!("{}{}", cible.url_base(), chemin.trim_start_matches('/'));
    let mut rep = agent.get(&url).header("Connection", "close").call().ok()?;
    let code = rep.status().as_u16();
    let redirection = rep
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let taille = rep.body_mut().read_to_vec().ok()?.len() as u64;
    Some(Chemin {
        chemin: chemin.to_string(),
        code,
        taille,
        redirection,
    })
}
