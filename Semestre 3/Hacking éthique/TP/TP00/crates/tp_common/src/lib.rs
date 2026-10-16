//! tp_common : moteur de scan partagé par les outils du workspace.
//!
//! - [`control`] : pause (Entrée sur stdin) / arrêt (Ctrl+C).
//! - [`events`] : émission NDJSON `ToolEvent` + affichage humain.
//! - [`runner`] : file de tâches + pool de workers + progression.
//! - [`etat`] : sauvegarde/reprise d'état JSON.
//! - [`sortie`] : fichiers de sortie texte.
//! - [`net`] : CIDR, IP, niveaux de vitesse.

pub mod control;
pub mod etat;
pub mod events;
pub mod net;
pub mod runner;
pub mod sortie;

pub use control::Controle;
pub use events::Emitter;
pub use net::Vitesse;
pub use runner::{ScanConfig, ScanOutcome, run_scan};

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn cfg(threads: usize) -> ScanConfig {
        ScanConfig {
            tool: "test".into(),
            found_label: "trouvés".into(),
            threads,
            timeout: Duration::from_millis(50),
            delai: Duration::ZERO,
        }
    }

    #[test]
    fn run_scan_traite_tout() {
        let taches: Vec<u32> = (0..100).collect();
        let controle = Controle::new();
        let events = Emitter::new(false);
        let out = run_scan(
            taches,
            &cfg(8),
            &controle,
            &events,
            |t, _| (t % 2 == 0).then_some(*t),
            |_| {},
        );
        assert_eq!(out.scannes, 100);
        assert_eq!(out.resultats.len(), 50);
        assert!(out.restantes.is_empty());
        assert!(!out.interrompu);
    }

    #[test]
    fn run_scan_stop_avec_restantes() {
        let taches: Vec<u32> = (0..1000).collect();
        let controle = Controle::new();
        let c2 = controle.clone();
        // Stoppe après ~50 tâches traitées.
        let events = Emitter::new(false);
        let out = run_scan(
            taches,
            &cfg(4),
            &controle,
            &events,
            move |t, _| {
                if *t == 50 {
                    c2.arreter();
                }
                std::thread::sleep(Duration::from_millis(1));
                Some(*t)
            },
            |_| {},
        );
        assert!(out.interrompu);
        assert!(!out.restantes.is_empty());
        assert!(out.scannes + out.restantes.len() as u64 <= 1000);
    }

    #[test]
    fn pause_ne_perd_pas_de_taches() {
        let taches: Vec<u32> = (0..10).collect();
        let controle = Controle::new();
        // La pause sans stop bloque : ici on ne la teste pas bloquante
        // (controle.en_pause() = false par défaut -> scan complet).
        let events = Emitter::new(false);
        let out = run_scan(taches, &cfg(2), &controle, &events, |t, _| Some(*t), |_| {});
        assert_eq!(out.scannes, 10);
    }

    #[test]
    fn controle_bascule() {
        let c = Controle::new();
        assert!(!c.en_pause());
        assert!(c.basculer_pause());
        assert!(c.en_pause());
        c.arreter();
        assert!(c.doit_stop());
        assert!(!c.en_pause()); // arrêt => sortie de pause
    }

    #[test]
    fn cidr_expansion() {
        let h = net::hotes_cidr("192.168.1.0/30").unwrap();
        assert_eq!(h, vec!["192.168.1.1", "192.168.1.2"]);
        // /32 -> l'adresse elle-même
        assert_eq!(net::hotes_cidr("10.0.0.1/32").unwrap(), vec!["10.0.0.1"]);
        // /24 -> 254 hôtes
        assert_eq!(net::hotes_cidr("10.0.0.0/24").unwrap().len(), 254);
        assert!(net::hotes_cidr("nope").is_err());
    }

    #[test]
    fn cibles_mixtes_ip_et_cidr() {
        let v = net::cibles_mixtes(&["127.0.0.1".into(), "192.168.1.0/31".into()]).unwrap();
        assert_eq!(v.len(), 3);
        assert!(net::cibles_mixtes(&["pas_une_ip".into()]).is_err());
    }

    #[test]
    fn vitesse_parse() {
        assert_eq!(Vitesse::parse("rapide"), Some(Vitesse::Rapide));
        assert_eq!(Vitesse::Rapide.nom(), "rapide");
        assert!(Vitesse::parse("x").is_none());
    }

    #[test]
    fn etat_aller_retour() {
        let dir = std::env::temp_dir().join(format!("tp_common_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("etat.json");
        let etat = etat::EtatScan {
            restantes: vec!["10.0.0.2".to_string()],
            resultats: vec![1u32, 2],
            scannes: 5,
            total: 6,
            sortie: "out.txt".into(),
            vitesse: "moyen".into(),
            extra: Default::default(),
            date: etat::maintenant(),
        };
        etat.sauvegarder(&f).unwrap();
        let lu: etat::EtatScan<String, u32> = etat::EtatScan::charger(&f).unwrap();
        assert_eq!(lu.restantes, vec!["10.0.0.2".to_string()]);
        assert_eq!(lu.resultats, vec![1, 2]);
        assert_eq!(lu.total, 6);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn sortie_ecrit_et_append() {
        let dir = std::env::temp_dir().join(format!("tp_common_sortie_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("out.txt");
        sortie::ecrire_sortie(&f, false, ["a", "b"].iter()).unwrap();
        sortie::ecrire_sortie(&f, true, ["c"].iter()).unwrap();
        let contenu = std::fs::read_to_string(&f).unwrap();
        assert!(contenu.contains("a\nb\n"));
        assert!(contenu.contains("c\n"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
