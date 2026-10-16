//! fuzzing_http : découverte de chemins HTTP par force brute (port Rust de TP03).

pub mod fuzz;
pub mod http;

#[cfg(test)]
mod tests {
    use super::*;
    use http::*;
    use std::collections::BTreeSet;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use tp_common::Vitesse;
    use tp_proto::{Chemin, PortOuvert, PortsFile};

    // ---- parser_cible ----

    #[test]
    fn parse_urls() {
        let c = parser_cible("http://10.0.0.1/dvwa").unwrap();
        assert_eq!(
            (c.scheme.as_str(), c.host.as_str(), c.port, c.base.as_str()),
            ("http", "10.0.0.1", 80, "/dvwa/")
        );
        let c = parser_cible("https://example.com").unwrap();
        assert_eq!(
            (c.scheme.as_str(), c.port, c.base.as_str()),
            ("https", 443, "/")
        );
        let c = parser_cible("10.0.0.1:8080").unwrap();
        assert_eq!((c.scheme.as_str(), c.port), ("http", 8080));
        assert!(parser_cible("ftp://x").is_err());
    }

    // ---- parser_codes ----

    #[test]
    fn codes_liste_et_plages() {
        let c = parser_codes("200,301").unwrap();
        assert!(c.contains(&200) && c.contains(&301) && !c.contains(&404));
        let c = parser_codes("200-203,500").unwrap();
        assert_eq!(c, BTreeSet::from([200, 201, 202, 203, 500]));
        assert!(parser_codes("50").is_err());
        assert!(parser_codes("999").is_err());
        assert!(parser_codes("").is_err());
    }

    // ---- construire_chemins ----

    #[test]
    fn chemins_avec_extensions() {
        let dir = std::env::temp_dir().join(format!("fuzz_wl_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wl = dir.join("w.txt");
        std::fs::write(&wl, "# commentaire\nadmin\n/index.php\nconfig\n\n").unwrap();
        let c = construire_chemins(&wl, &["php".into(), "txt".into()]).unwrap();
        assert!(c.contains(&"admin".to_string()));
        assert!(c.contains(&"admin.php".to_string()));
        assert!(c.contains(&"admin.txt".to_string()));
        assert!(c.contains(&"index.php".to_string()));
        // pas de double extension sur les mots contenant un point
        assert!(!c.contains(&"index.php.php".to_string()));
        assert_eq!(c.len(), 7); // admin+2ext, index.php, config+2ext
        std::fs::remove_dir_all(&dir).ok();
    }

    // ---- urls_depuis_ports ----

    #[test]
    fn urls_https_sur_443_8443() {
        let pf = PortsFile {
            tool: "port_scan".into(),
            date: "".into(),
            ports: vec![
                PortOuvert {
                    ip: "10.0.0.1".into(),
                    port: 80,
                    service: "".into(),
                    latence_ms: None,
                    banniere: "".into(),
                    nom: "".into(),
                },
                PortOuvert {
                    ip: "10.0.0.1".into(),
                    port: 443,
                    service: "".into(),
                    latence_ms: None,
                    banniere: "".into(),
                    nom: "".into(),
                },
                PortOuvert {
                    ip: "10.0.0.1".into(),
                    port: 8443,
                    service: "".into(),
                    latence_ms: None,
                    banniere: "".into(),
                    nom: "".into(),
                },
                PortOuvert {
                    ip: "10.0.0.1".into(),
                    port: 80,
                    service: "".into(),
                    latence_ms: None,
                    banniere: "".into(),
                    nom: "".into(),
                },
            ],
        };
        let urls = urls_depuis_ports(&pf);
        assert_eq!(
            urls,
            vec![
                "http://10.0.0.1:80/".to_string(),
                "https://10.0.0.1:443/".to_string(),
                "https://10.0.0.1:8443/".to_string(),
            ]
        );
    }

    // ---- requête réelle : mini-serveur HTTP local ----

    /// Mini-serveur HTTP : répond 200 "ok-admin" sur /admin, 301 sur /redir, 404 sinon.
    fn serveur_test() -> u16 {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut s) = stream else { break };
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut ligne = String::new();
                if r.read_line(&mut ligne).is_err() {
                    continue;
                }
                let path = ligne.split_whitespace().nth(1).unwrap_or("/").to_string();
                // vide le reste des en-têtes
                let mut tmp = String::new();
                loop {
                    tmp.clear();
                    if r.read_line(&mut tmp)
                        .map(|n| n == 0 || tmp == "\r\n")
                        .unwrap_or(true)
                    {
                        break;
                    }
                }
                let (status, corps, extra) = match path.as_str() {
                    "/admin" => ("200 OK", "contenu-admin", ""),
                    "/redir" => ("301 Moved", "", "Location: /admin\r\n"),
                    _ => ("404 Not Found", "nope", ""),
                };
                let _ = write!(
                    s,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n{corps}",
                    corps.len()
                );
            }
        });
        port
    }

    #[test]
    fn requete_reelle_200_301_404() {
        let port = serveur_test();
        let cible = parser_cible(&format!("http://127.0.0.1:{port}/")).unwrap();
        let ag = agent(std::time::Duration::from_secs(2));
        let r = requete(&ag, &cible, "admin").unwrap();
        assert_eq!(r.code, 200);
        assert_eq!(r.taille, "contenu-admin".len() as u64);
        let r = requete(&ag, &cible, "redir").unwrap();
        assert_eq!(r.code, 301);
        assert_eq!(r.redirection, "/admin");
        let r = requete(&ag, &cible, "inexistant").unwrap();
        assert_eq!(r.code, 404);
    }

    #[test]
    fn executer_fuzz_local() {
        let port = serveur_test();
        let cible = parser_cible(&format!("http://127.0.0.1:{port}/")).unwrap();
        let dir = std::env::temp_dir().join(format!("fuzz_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("res.txt");
        let jout = dir.join("res.json");
        let bilan = fuzz::executer(fuzz::Params {
            cible,
            url_origine: format!("http://127.0.0.1:{port}/"),
            codes_spec: "200,301".into(),
            taches: vec!["admin".into(), "redir".into(), "inexistant".into()],
            resultats_init: vec![],
            scannes_init: 0,
            codes_ok: parser_codes("200,301").unwrap(),
            desc: "test".into(),
            vitesse: Vitesse::Rapide,
            threads: Some(4),
            append: false,
            output: out.clone(),
            json_out: jout.clone(),
            etat: dir.join("etat.json"),
            events: false,
            interactive: false,
        })
        .unwrap();
        // 200 et 301 gardés, 404 filtré
        assert_eq!(bilan.trouves, 2);
        assert_eq!(bilan.scannes, 3);
        let fj: tp_proto::FuzzFile =
            serde_json::from_str(&std::fs::read_to_string(&jout).unwrap()).unwrap();
        assert_eq!(fj.resultats.len(), 2);
        assert!(
            fj.resultats
                .iter()
                .any(|c| c.chemin == "admin" && c.code == 200)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn lignes_sortie_format() {
        let r = vec![Chemin {
            chemin: "admin".into(),
            code: 200,
            taille: 1234,
            redirection: "".into(),
        }];
        let l = fuzz::lignes_sortie("d", &r);
        assert!(l[0].starts_with("# Fuzzing HTTP"));
        assert_eq!(l[2], "# Chemins trouvés (1) :");
        assert!(l[4].contains("/admin"));
        assert!(l[4].contains("200"));
    }
}
