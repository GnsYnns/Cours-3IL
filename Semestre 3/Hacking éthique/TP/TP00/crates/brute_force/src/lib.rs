//! brute_force : test d'authentification par dictionnaires croisés.
//!
//! v1 : services `ftp` (USER/PASS en clair) et `http-basic`
//! (en-tête `Authorization: Basic`). Tâche = couple (user, pass) du
//! produit cartésien des deux listes, parallélisé via `run_scan`.
//!
//! Usage labo uniquement : cibles autorisées / environnements de TP.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use tp_common::{Controle, Emitter, ScanConfig, ScanOutcome, run_scan};
use tp_proto::ToolEvent;

/// Service attaqué.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Ftp,
    HttpBasic,
    HttpForm,
}

impl Service {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "ftp" => Some(Self::Ftp),
            "http-basic" | "http" => Some(Self::HttpBasic),
            "http-form" | "form" => Some(Self::HttpForm),
            _ => None,
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Ftp => "ftp",
            Self::HttpBasic => "http-basic",
            Self::HttpForm => "http-form",
        }
    }

    /// Port par défaut du service.
    pub fn port_defaut(self) -> u16 {
        match self {
            Self::Ftp => 21,
            Self::HttpBasic | Self::HttpForm => 80,
        }
    }
}

/// Identifiants trouvés.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cred {
    pub user: String,
    pub pass: String,
    pub service: String,
}

/// Fichier JSON de sortie.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BruteFile {
    pub tool: String,
    pub date: String,
    pub cible: String,
    pub service: String,
    pub trouvees: Vec<Cred>,
    pub essais: u64,
}

/// Encodage base64 standard (sans dépendance externe).
pub fn b64(data: &str) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b = data.as_bytes();
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = c.iter().fold(0u32, |acc, &x| (acc << 8) | x as u32) << ((3 - c.len()) * 8);
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Lit une ligne de réponse (avec timeout).
fn lire_ligne(r: &mut BufReader<TcpStream>) -> std::io::Result<String> {
    let mut s = String::new();
    r.read_line(&mut s)?;
    Ok(s)
}

/// Tentative FTP : banner 220 → USER → 331 → PASS → 230 = succès.
pub fn tenter_ftp(addr: &str, user: &str, pass: &str, timeout: Duration) -> bool {
    let sa = match addr.to_socket_addrs().ok().and_then(|mut a| a.next()) {
        Some(s) => s,
        None => return false,
    };
    let Ok(mut s) = TcpStream::connect_timeout(&sa, timeout) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(timeout));
    let _ = s.set_write_timeout(Some(timeout));
    let mut r = BufReader::new(match s.try_clone() {
        Ok(c) => c,
        Err(_) => return false,
    });
    let envoyer = |s: &mut TcpStream, cmd: &str| s.write_all(format!("{cmd}\r\n").as_bytes());
    // Banner.
    if lire_ligne(&mut r)
        .map(|l| !l.starts_with("220"))
        .unwrap_or(true)
    {
        return false;
    }
    if envoyer(&mut s, &format!("USER {user}")).is_err() {
        return false;
    }
    let rep = match lire_ligne(&mut r) {
        Ok(l) => l,
        Err(_) => return false,
    };
    if rep.starts_with("230") {
        return true; // login sans mot de passe (rare)
    }
    if !rep.starts_with("331") {
        return false;
    }
    if envoyer(&mut s, &format!("PASS {pass}")).is_err() {
        return false;
    }
    matches!(lire_ligne(&mut r), Ok(l) if l.starts_with("230"))
}

/// Tentative HTTP basic-auth : GET / → 2xx = succès.
/// `cible` accepte `host:port`, `host` (port 80) ou une URL complète.
pub fn tenter_http_basic(cible: &str, user: &str, pass: &str, timeout: Duration) -> bool {
    let url = if cible.starts_with("http") {
        cible.to_string()
    } else {
        format!("http://{cible}/")
    };
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .new_agent();
    let auth = format!("Basic {}", b64(&format!("{user}:{pass}")));
    match agent.get(&url).header("Authorization", &auth).call() {
        Ok(rep) => (200..400).contains(&rep.status().as_u16()),
        Err(ureq::Error::StatusCode(401 | 403)) => false,
        Err(_) => false,
    }
}

/// Tentative HTTP form : POST `champ_u=u&champ_p=p` urlencodé.
/// Succès : `marqueur` non vide trouvé dans le corps, sinon redirection 3xx
/// (cas classique d'un login qui renvoie vers la page d'accueil).
pub fn tenter_http_form(
    url: &str,
    champ_u: &str,
    champ_p: &str,
    user: &str,
    pass: &str,
    marqueur: &str,
    timeout: Duration,
) -> bool {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .build()
        .new_agent();
    let corps = format!(
        "{champ_u}={}&{champ_p}={}",
        encodage_url(user),
        encodage_url(pass)
    );
    let mut rep = match agent
        .post(url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Connection", "close")
        .send(corps.as_str())
    {
        Ok(r) => r,
        Err(_) => return false,
    };
    if !marqueur.is_empty() {
        return rep
            .body_mut()
            .read_to_string()
            .map(|b| b.contains(marqueur))
            .unwrap_or(false);
    }
    (300..400).contains(&rep.status().as_u16())
}

/// Encodage `application/x-www-form-urlencoded` minimal.
fn encodage_url(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Construit l'URL du formulaire : `cible` avec un chemin de page
/// (`http://h/login.php`) telle quelle, sinon `http://{cible}{chemin}`.
pub fn url_form(cible: &str, chemin: &str) -> String {
    if let Some(reste) = cible
        .strip_prefix("http://")
        .or_else(|| cible.strip_prefix("https://"))
    {
        // Chemin après `hôte[:port]` : `/login.php` → URL complète telle quelle ;
        // `/` ou vide → on ajoute le chemin paramétré.
        let base = cible.trim_end_matches('/');
        match reste.find('/') {
            Some(i) if reste[i..].trim_end_matches('/').len() > 1 => return base.to_string(),
            _ => return format!("{base}{}", normalise_chemin(chemin)),
        }
    }
    format!(
        "http://{}{}",
        cible.trim_end_matches('/'),
        normalise_chemin(chemin)
    )
}

fn normalise_chemin(c: &str) -> String {
    let c = c.trim();
    if c.is_empty() {
        "/".into()
    } else if c.starts_with('/') {
        c.to_string()
    } else {
        format!("/{c}")
    }
}

/// Une tâche = un couple (user, pass).
pub type Tache = (String, String);

/// Produit cartésien users × passwords.
pub fn taches_brute(users: &[String], passes: &[String]) -> Vec<Tache> {
    let mut out = Vec::with_capacity(users.len() * passes.len());
    for u in users {
        for p in passes {
            out.push((u.clone(), p.clone()));
        }
    }
    out
}

/// Options du service `http-form`.
#[derive(Clone)]
pub struct FormOpts {
    pub url: String,
    pub champ_u: String,
    pub champ_p: String,
    /// Texte à trouver dans le corps (vide = succès sur redirection 3xx).
    pub marqueur: String,
}

/// Paramètres d'exécution.
pub struct Params {
    pub service: Service,
    pub cible: String,
    pub taches: Vec<Tache>,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
    pub desc: String,
    /// Requis quand `service == HttpForm`.
    pub form: Option<FormOpts>,
}

/// Lance le brute force : événements `Start`/`Hit`/`Done`.
pub fn executer(
    p: Params,
    controle: &Controle,
    events: &Emitter,
) -> anyhow::Result<ScanOutcome<Tache, Cred>> {
    events.emit(&ToolEvent::Start {
        tool: "brute_force".into(),
        total: p.taches.len() as u64,
        desc: p.desc.clone(),
    });
    let cfg = ScanConfig {
        tool: "brute_force".into(),
        found_label: "trouvés".into(),
        threads: p.threads,
        timeout: p.timeout,
        delai: p.delai,
    };
    let service = p.service;
    let cible = p.cible.clone();
    let timeout = p.timeout;
    let form = p.form.clone();
    let out = run_scan(
        p.taches.clone(),
        &cfg,
        controle,
        events,
        move |(u, pw), _cfg| {
            let ok = match service {
                Service::Ftp => tenter_ftp(&cible, u, pw, timeout),
                Service::HttpBasic => tenter_http_basic(&cible, u, pw, timeout),
                Service::HttpForm => match &form {
                    Some(f) => tenter_http_form(
                        &f.url,
                        &f.champ_u,
                        &f.champ_p,
                        u,
                        pw,
                        &f.marqueur,
                        timeout,
                    ),
                    None => false,
                },
            };
            ok.then(|| Cred {
                user: u.clone(),
                pass: pw.clone(),
                service: service.nom().into(),
            })
        },
        |_| {},
    );
    for c in &out.resultats {
        events.emit(&ToolEvent::Hit {
            data: serde_json::json!({"user": c.user, "pass": c.pass, "service": c.service}),
        });
        events.hit(&format!("[+] {}:{}@{}", c.user, c.pass, c.service));
    }
    Ok(out)
}

/// Charge un fichier de lignes (users ou passwords).
pub fn charger_liste(path: &std::path::Path) -> anyhow::Result<Vec<String>> {
    let contenu = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("liste introuvable : {} : {e}", path.display()))?;
    Ok(contenu
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

/// Construit le fichier de sortie.
pub fn brute_file(service: Service, cible: &str, trouvees: Vec<Cred>, essais: u64) -> BruteFile {
    BruteFile {
        tool: "brute_force".into(),
        date: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        cible: cible.to_string(),
        service: service.nom().into(),
        trouvees,
        essais,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn b64_reference() {
        assert_eq!(b64("admin:admin"), "YWRtaW46YWRtaW4=");
        assert_eq!(b64("a"), "YQ==");
        assert_eq!(b64("ab"), "YWI=");
        assert_eq!(b64(""), "");
    }

    #[test]
    fn produit_cartesien() {
        let u = vec!["a".into(), "b".into()];
        let p = vec!["1".into(), "2".into(), "3".into()];
        let t = taches_brute(&u, &p);
        assert_eq!(t.len(), 6);
        assert_eq!(t[0], ("a".to_string(), "1".to_string()));
    }

    /// Mini serveur FTP factice : accepte user=admin pass=s3cret.
    fn serveur_ftp() -> u16 {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for st in l.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut w = st.try_clone().unwrap();
                    let mut r = BufReader::new(st);
                    let mut user_ok = false;
                    let _ = w.write_all(b"220 fake-ftp\r\n");
                    let mut buf = String::new();
                    while r.read_line(&mut buf).unwrap_or(0) > 0 {
                        let l = buf.trim().to_string();
                        buf.clear();
                        if let Some(u) = l.strip_prefix("USER ") {
                            user_ok = u == "admin";
                            let _ = w.write_all(b"331 pass?\r\n");
                        } else if l.starts_with("PASS ") {
                            let ok = user_ok && l.strip_prefix("PASS ") == Some("s3cret");
                            let _ = w.write_all(if ok { b"230 ok\r\n" } else { b"530 no\r\n" });
                        } else {
                            let _ = w.write_all(b"500 ?\r\n");
                        }
                    }
                });
            }
        });
        port
    }

    #[test]
    fn ftp_accepte_bon_couple() {
        let port = serveur_ftp();
        let addr = format!("127.0.0.1:{port}");
        let t = Duration::from_secs(2);
        assert!(tenter_ftp(&addr, "admin", "s3cret", t));
        assert!(!tenter_ftp(&addr, "admin", "wrong", t));
        assert!(!tenter_ftp(&addr, "nobody", "s3cret", t));
    }

    /// Mini serveur HTTP : 200 si Authorization: Basic dGVzdDp0b3Rv.
    fn serveur_http() -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let requetes = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let rq = requetes.clone();
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for st in l.incoming().flatten() {
                let mut r = BufReader::new(st.try_clone().unwrap());
                let mut w = st;
                let mut req = String::new();
                let mut buf = String::new();
                while r.read_line(&mut buf).unwrap_or(0) > 0 && buf != "\r\n" {
                    req.push_str(&buf);
                    buf.clear();
                }
                rq.lock().unwrap().push(req.clone());
                // Insensible à la casse sur le schéma/header ; le token
                // base64 est comparé via les deux minuscules.
                let attendu = format!("basic {}", b64("test:toto")).to_lowercase();
                let ok = req.to_lowercase().contains(&attendu);
                let rep = if ok {
                    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok"
                } else {
                    "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n"
                };
                let _ = w.write_all(rep.as_bytes());
            }
        });
        (port, requetes)
    }

    #[test]
    fn http_basic_accepte_bon_couple() {
        let (port, requetes) = serveur_http();
        let cible = format!("127.0.0.1:{port}");
        let t = Duration::from_secs(3);
        assert!(
            tenter_http_basic(&cible, "test", "toto", t),
            "requêtes reçues : {:?}",
            requetes.lock().unwrap()
        );
        assert!(!tenter_http_basic(&cible, "test", "nope", t));
    }

    #[test]
    fn executer_collecte_les_trouvees() {
        let port = serveur_ftp();
        let out = executer(
            Params {
                service: Service::Ftp,
                cible: format!("127.0.0.1:{port}"),
                taches: taches_brute(
                    &["admin".into(), "root".into()],
                    &["x".into(), "s3cret".into()],
                ),
                threads: 2,
                delai: Duration::ZERO,
                timeout: Duration::from_secs(2),
                desc: "t".into(),
                form: None,
            },
            &Controle::new(),
            &Emitter::new(false),
        )
        .unwrap();
        assert_eq!(out.scannes, 4);
        assert_eq!(out.resultats.len(), 1);
        assert_eq!(out.resultats[0].pass, "s3cret");
    }

    /// Mini serveur POST form : 302 si user=admin pass=toto, 200 sinon.
    fn serveur_form() -> u16 {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for st in l.incoming().flatten() {
                let mut r = BufReader::new(st.try_clone().unwrap());
                let mut w = st;
                let mut req = String::new();
                let mut buf = String::new();
                let mut len = 0usize;
                while r.read_line(&mut buf).unwrap_or(0) > 0 && buf != "\r\n" {
                    if buf.to_lowercase().starts_with("content-length:") {
                        len = buf[15..].trim().parse().unwrap_or(0);
                    }
                    buf.clear();
                }
                let mut corps = vec![0u8; len];
                use std::io::Read;
                let _ = r.read_exact(&mut corps);
                req.push_str(&String::from_utf8_lossy(&corps));
                let ok = req.contains("username=admin&password=toto")
                    || req.contains("password=toto&username=admin");
                let rep = if ok {
                    "HTTP/1.1 302 Found\r\nLocation: /accueil.php\r\nContent-Length: 0\r\n\r\n"
                } else {
                    "HTTP/1.1 200 OK\r\nContent-Length: 12\r\n\r\nlogin failed"
                };
                let _ = w.write_all(rep.as_bytes());
            }
        });
        port
    }

    #[test]
    fn http_form_302_succes() {
        let port = serveur_form();
        let url = format!("http://127.0.0.1:{port}/login.php");
        let t = Duration::from_secs(3);
        assert!(tenter_http_form(
            &url, "username", "password", "admin", "toto", "", t
        ));
        assert!(!tenter_http_form(
            &url, "username", "password", "admin", "nope", "", t
        ));
        // Marqueur texte : 200 avec le mot 'accueil' dans le corps.
        assert!(tenter_http_form(
            &url, "username", "password", "admin", "nope", "failed", t
        ));
    }

    #[test]
    fn url_form_construction() {
        assert_eq!(
            url_form("10.0.0.1:8000", "/login.php"),
            "http://10.0.0.1:8000/login.php"
        );
        assert_eq!(
            url_form("http://10.0.0.1:8000/", "login.php"),
            "http://10.0.0.1:8000/login.php"
        );
        assert_eq!(
            url_form("http://10.0.0.1:8000/login.php", "/autre.php"),
            "http://10.0.0.1:8000/login.php"
        );
    }
}
