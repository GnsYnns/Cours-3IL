//! port_scan : scan de ports TCP multithreadé (port Rust de TP02).

pub mod hotes;
pub mod ports;
pub mod scan;

#[cfg(test)]
mod tests {
    use super::*;
    use hotes::Tache;
    use ports::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::time::Duration;
    use tp_common::Vitesse;

    // ---- parser_ports ----

    #[test]
    fn parse_commun_et_tous() {
        assert_eq!(parser_ports("commun").unwrap(), PORTS_COMMUNS.to_vec());
        assert_eq!(parser_ports("tous").unwrap().len(), 65535);
    }

    #[test]
    fn parse_categories_listes_plages() {
        assert_eq!(parser_ports("dns").unwrap(), vec![53]);
        assert_eq!(parser_ports("22,80").unwrap(), vec![22, 80]);
        assert_eq!(parser_ports("80-83").unwrap(), vec![80, 81, 82, 83]);
        // combinaison + tri + dédup
        let v = parser_ports("web,53,80,9000-9002").unwrap();
        assert!(v.contains(&443) && v.contains(&53) && v.contains(&9001));
        assert_eq!(v.iter().filter(|&&p| p == 80).count(), 1);
        let mut trie = v.clone();
        trie.sort_unstable();
        assert_eq!(v, trie);
    }

    #[test]
    fn parse_erreurs() {
        assert!(parser_ports("0").is_err());
        assert!(parser_ports("70000").is_err());
        assert!(parser_ports("10-5").is_err());
        assert!(parser_ports("pipo").is_err());
    }

    // ---- service_probable ----

    #[test]
    fn service_depuis_banniere() {
        assert_eq!(service_probable(2222, "SSH-2.0-OpenSSH_8.9"), "ssh");
        assert_eq!(service_probable(5900, "RFB 003.008"), "vnc");
        assert_eq!(service_probable(21, "220 FTP ready"), "ftp");
        assert_eq!(service_probable(25, "220 mail ESMTP"), "smtp");
    }

    #[test]
    fn service_depuis_table() {
        assert_eq!(service_probable(80, ""), "http");
        assert_eq!(service_probable(3306, ""), "mysql");
        assert_eq!(service_probable(5432, ""), "postgresql");
        assert_eq!(service_probable(49999, ""), "inconnu");
    }

    // ---- scan_port réel (localhost) ----

    /// Ouvre un listener TCP local sur un port éphémère.
    fn listener_local() -> (TcpListener, u16) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        (l, port)
    }

    #[test]
    fn scan_port_ouvert_detecte() {
        let (_l, port) = listener_local();
        let r = scan_port("127.0.0.1", port, Duration::from_millis(500));
        let r = r.expect("le port local devrait être ouvert");
        assert_eq!(r.port, port);
        assert_eq!(r.ip, "127.0.0.1");
        assert!(r.latence_ms.is_some());
    }

    #[test]
    fn scan_port_ferme_renvoie_none() {
        // Port presque sûrement fermé : on bind puis on drop.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let r = scan_port("127.0.0.1", port, Duration::from_millis(300));
        assert!(r.is_none());
    }

    #[test]
    fn scan_port_banniere() {
        let (l, port) = listener_local();
        let t = std::thread::spawn(move || {
            if let Ok((mut s, _)) = l.accept() {
                let _ = s.write_all(b"SSH-2.0-TestBanner\r\n");
            }
        });
        let r = scan_port("127.0.0.1", port, Duration::from_millis(800)).unwrap();
        t.join().unwrap();
        assert!(r.banniere.starts_with("SSH-"));
        assert_eq!(r.service, "ssh");
    }

    // ---- formats de sortie ----

    #[test]
    fn tri_numerique_ip() {
        let mut v = vec![
            tp_proto::PortOuvert {
                ip: "10.0.0.10".into(),
                port: 80,
                service: "http".into(),
                latence_ms: Some(1.0),
                banniere: "".into(),
                nom: "".into(),
            },
            tp_proto::PortOuvert {
                ip: "10.0.0.9".into(),
                port: 443,
                service: "https".into(),
                latence_ms: Some(1.0),
                banniere: "".into(),
                nom: "".into(),
            },
        ];
        scan::trier(&mut v);
        assert_eq!(v[0].ip, "10.0.0.9");
    }

    #[test]
    fn lignes_sortie_format() {
        let r = vec![tp_proto::PortOuvert {
            ip: "127.0.0.1".into(),
            port: 80,
            service: "http".into(),
            latence_ms: Some(1.23),
            banniere: "".into(),
            nom: "hote".into(),
        }];
        let l = scan::lignes_sortie("test", &r);
        assert!(l[0].starts_with("# Scan de ports"));
        assert_eq!(l[2], "# Ports ouverts (1) :");
        assert!(l[4].contains("127.0.0.1"));
        assert!(l[4].contains("hote"));
    }

    // ---- exécution complète contre un listener local ----

    #[test]
    fn executer_scan_local() {
        let (_l, port) = listener_local();
        let dir = std::env::temp_dir().join(format!("port_scan_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("res.txt");
        let jout = dir.join("res.json");
        let etat = dir.join("etat.json");
        let bilan = scan::executer(scan::Params {
            taches: vec![
                Tache {
                    ip: "127.0.0.1".into(),
                    nom: "".into(),
                    port,
                },
                Tache {
                    ip: "127.0.0.1".into(),
                    nom: "".into(),
                    port: 1,
                },
            ],
            resultats_init: vec![],
            scannes_init: 0,
            desc: "test".into(),
            vitesse: Vitesse::Rapide,
            threads: Some(4),
            output: out.clone(),
            json_out: jout.clone(),
            etat,
            events: false,
            interactive: false,
        })
        .unwrap();
        assert_eq!(bilan.ouverts, 1);
        assert_eq!(bilan.scannes, 2);
        assert!(!bilan.interrompu);
        let txt = std::fs::read_to_string(&out).unwrap();
        assert!(txt.contains(&port.to_string()));
        let pj: tp_proto::PortsFile =
            serde_json::from_str(&std::fs::read_to_string(&jout).unwrap()).unwrap();
        assert_eq!(pj.ports.len(), 1);
        assert_eq!(pj.ports[0].port, port);
        std::fs::remove_dir_all(&dir).ok();
    }

    // ---- fichiers d'hôtes ----

    #[test]
    fn lire_hotes_txt_et_json() {
        let dir = std::env::temp_dir().join(format!("ps_hotes_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let txt = dir.join("sweep.txt");
        std::fs::write(
            &txt,
            "# commentaire\n10.0.0.1        | monhote | 1 ms | 64 | Linux\n\
             10.0.0.2        | -       | 2 ms | 64 | Linux\npasip       | x\n",
        )
        .unwrap();
        let hotes = hotes::lire_hotes_fichier(&txt).unwrap();
        assert_eq!(hotes.len(), 2);
        assert_eq!(hotes[0].nom, "monhote");
        assert_eq!(hotes[1].nom, "");

        let js = dir.join("sweep.json");
        std::fs::write(
            &js,
            r#"{"tool":"ping_sweep","date":"x","hotes":[{"ip":"10.0.0.3","nom":"h3","latence_ms":1.0,"ttl":64,"os":"Linux/Unix"}]}"#,
        )
        .unwrap();
        let hotes = hotes::lire_hotes_json(&js).unwrap();
        assert_eq!(hotes.len(), 1);
        assert_eq!(hotes[0].ip, "10.0.0.3");

        // Document item foreach : un hôte unitaire est accepté.
        let item = dir.join("fe_item_0.json");
        std::fs::write(
            &item,
            r#"{"tool":"foreach_item","index":0,"item":{"ip":"10.0.0.9","nom":"h9"},"value":"10.0.0.9","type":"texte"}"#,
        )
        .unwrap();
        let hotes = hotes::lire_hotes_json(&item).unwrap();
        assert_eq!(hotes.len(), 1);
        assert_eq!(hotes[0].ip, "10.0.0.9");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn construire_taches_cartesien() {
        let hotes = vec![
            tp_proto::Hote {
                ip: "1.1.1.1".into(),
                nom: "".into(),
                latence_ms: None,
                ttl: None,
                os: "".into(),
            },
            tp_proto::Hote {
                ip: "2.2.2.2".into(),
                nom: "".into(),
                latence_ms: None,
                ttl: None,
                os: "".into(),
            },
        ];
        let t = hotes::construire_taches(&hotes, &[80, 443]);
        assert_eq!(t.len(), 4);
        assert_eq!(t[3].port, 443);
    }
}
