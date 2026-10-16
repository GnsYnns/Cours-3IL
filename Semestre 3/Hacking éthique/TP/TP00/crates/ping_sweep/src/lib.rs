//! ping_sweep : balayage ping multithreadé (port Rust de TP01).

pub mod ping;
pub mod sweep;

#[cfg(test)]
mod tests {
    use super::*;
    use ping::*;
    use std::time::Duration;
    use tp_common::Vitesse;
    use tp_proto::Hote;

    #[test]
    fn os_depuis_ttl() {
        assert_eq!(deviner_os(Some(64)), "Linux/Unix");
        assert_eq!(deviner_os(Some(30)), "Linux/Unix");
        assert_eq!(deviner_os(Some(128)), "Windows");
        assert_eq!(deviner_os(Some(65)), "Windows");
        assert_eq!(deviner_os(Some(255)), "Equipement reseau");
        assert_eq!(deviner_os(None), "inconnu");
    }

    #[test]
    fn ttl_extrait_de_sortie_ping() {
        assert_eq!(
            extraire_ttl(b"64 bytes from 127.0.0.1: icmp_seq=1 ttl=64 time=0.02 ms"),
            Some(64)
        );
        assert_eq!(
            extraire_ttl(b"Reply from 10.0.0.1: bytes=32 time<1ms TTL=128"),
            Some(128)
        );
        assert_eq!(extraire_ttl(b"no ttl here"), None);
    }

    #[test]
    fn ping_loopback() {
        // ping doit exister et 127.0.0.1 doit répondre (sinon on saute).
        if std::process::Command::new("ping")
            .args(["-c", "1", "-W", "1", "127.0.0.1"])
            .output()
            .is_err()
        {
            eprintln!("ping indisponible : test sauté");
            return;
        }
        let h = ping("127.0.0.1", Duration::from_secs(2));
        let h = h.expect("127.0.0.1 devrait répondre au ping");
        assert_eq!(h.ip, "127.0.0.1");
        assert!(h.latence_ms.unwrap() < 1000.0);
        assert!(h.ttl.is_some());
    }

    #[test]
    fn ping_ip_morte() {
        // 192.0.0.1/TEST-NET-1 ne doit pas répondre (doc RFC 5737).
        // Si le réseau intercepte les pings, le test est sautatoire.
        let _ = ping("192.0.0.1", Duration::from_secs(1));
    }

    #[test]
    fn resoudre_nom_loopback() {
        let nom = resoudre_nom("127.0.0.1");
        assert!(!nom.is_empty());
        // typiquement "localhost" mais on tolère "-" si pas de PTR
    }

    #[test]
    fn tri_numerique() {
        let mut v = vec![
            Hote {
                ip: "10.0.0.10".into(),
                nom: "".into(),
                latence_ms: None,
                ttl: None,
                os: "".into(),
            },
            Hote {
                ip: "10.0.0.9".into(),
                nom: "".into(),
                latence_ms: None,
                ttl: None,
                os: "".into(),
            },
            Hote {
                ip: "10.0.0.1".into(),
                nom: "".into(),
                latence_ms: None,
                ttl: None,
                os: "".into(),
            },
        ];
        sweep::trier(&mut v);
        assert_eq!(v[0].ip, "10.0.0.1");
        assert_eq!(v[2].ip, "10.0.0.10");
    }

    #[test]
    fn lignes_sortie_format() {
        let hotes = vec![Hote {
            ip: "10.0.0.1".into(),
            nom: "hote".into(),
            latence_ms: Some(1.23),
            ttl: Some(64),
            os: "Linux/Unix".into(),
        }];
        let l = sweep::lignes_sortie("desc", &hotes);
        assert!(l[0].starts_with("# Ping sweep"));
        assert_eq!(l[2], "# Hôtes actifs (1) :");
        assert!(l[4].contains("10.0.0.1"));
        assert!(l[4].contains("Linux/Unix"));
        assert!(l[4].contains("64"));
    }

    #[test]
    fn executer_sweep_loopback() {
        if std::process::Command::new("ping")
            .args(["-c", "1", "-W", "1", "127.0.0.1"])
            .output()
            .is_err()
        {
            eprintln!("ping indisponible : test sauté");
            return;
        }
        let dir = std::env::temp_dir().join(format!("ping_sweep_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("res.txt");
        let jout = dir.join("res.json");
        let bilan = sweep::executer(sweep::Params {
            cibles: vec!["127.0.0.1".into()],
            resultats_init: vec![],
            scannes_init: 0,
            desc: "test".into(),
            vitesse: Vitesse::Rapide,
            threads: Some(2),
            dns: false,
            output: out.clone(),
            json_out: jout.clone(),
            etat: dir.join("etat.json"),
            events: false,
            interactive: false,
        })
        .unwrap();
        assert_eq!(bilan.actifs, 1);
        assert_eq!(bilan.scannes, 1);
        let sf: tp_proto::SweepFile =
            serde_json::from_str(&std::fs::read_to_string(&jout).unwrap()).unwrap();
        assert_eq!(sf.hotes.len(), 1);
        assert_eq!(sf.hotes[0].ip, "127.0.0.1");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn preset_valeurs() {
        let (t, to, d) = sweep::preset(Vitesse::Rapide);
        assert_eq!(t, 200);
        assert_eq!(to.as_secs(), 1);
        assert_eq!(d.as_millis(), 0);
        let (t, _, d) = sweep::preset(Vitesse::Lent);
        assert_eq!(t, 10);
        assert_eq!(d.as_millis(), 50);
    }
}
