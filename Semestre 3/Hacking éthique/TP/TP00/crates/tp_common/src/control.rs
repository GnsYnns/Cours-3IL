//! Contrôle d'exécution partagé : pause (Entrée) et arrêt (Ctrl+C).

use std::io::BufRead;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Événements de contrôle partagés entre le thread principal et les workers.
#[derive(Clone)]
pub struct Controle {
    pause: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

impl Default for Controle {
    fn default() -> Self {
        Self::new()
    }
}

impl Controle {
    pub fn new() -> Self {
        Self {
            pause: Arc::new(AtomicBool::new(false)),
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn en_pause(&self) -> bool {
        self.pause.load(Ordering::Relaxed)
    }

    pub fn doit_stop(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Demande l'arrêt propre (sort de la pause pour débloquer les workers).
    pub fn arreter(&self) {
        self.stop.store(true, Ordering::Relaxed);
        self.pause.store(false, Ordering::Relaxed);
    }

    pub fn basculer_pause(&self) -> bool {
        let nouveau = !self.en_pause();
        self.pause.store(nouveau, Ordering::Relaxed);
        nouveau
    }

    /// Installe le handler Ctrl+C : premier Ctrl+C = arrêt propre.
    /// (Le processus garde la main pour sauvegarder son état.)
    pub fn installer_ctrlc(&self) {
        let c = self.clone();
        ctrlc::set_handler(move || c.arreter()).expect("installation du handler Ctrl+C");
    }

    /// Thread d'écoute : chaque ligne reçue sur stdin bascule la pause.
    /// Fonctionne aussi quand stdin est un pipe (le moteur écrit "\n").
    /// Se termine tout seul à la fermeture de stdin (EOF).
    pub fn ecouter_stdin(&self) -> std::thread::JoinHandle<()> {
        let c = self.clone();
        std::thread::spawn(move || {
            let stdin = std::io::stdin();
            for ligne in stdin.lock().lines() {
                if c.doit_stop() || ligne.is_err() {
                    return;
                }
                let en_pause = c.basculer_pause();
                if en_pause {
                    eprintln!(
                        "[*] Pause. (Entrée = reprendre, \
                               Ctrl+C = sauvegarder et quitter)"
                    );
                } else {
                    eprintln!("[*] Reprise du scan...");
                }
            }
        })
    }
}
