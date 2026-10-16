//! Émetteur d'événements NDJSON vers le moteur + affichage humain.
//!
//! En mode `--events -` : les `ToolEvent` partent sérialisés en une ligne
//! JSON sur **stdout**, l'affichage humain bascule sur **stderr**.
//! Sinon : affichage humain normal sur stdout.

use std::io::Write;
use std::sync::Mutex;
use tp_proto::ToolEvent;

pub struct Emitter {
    actif: bool,
    lock: Mutex<()>,
}

impl Emitter {
    /// `events_spec` : "-" = stdout ; tout autre chemin non géré ici.
    pub fn new(actif: bool) -> Self {
        Self {
            actif,
            lock: Mutex::new(()),
        }
    }

    pub fn actif(&self) -> bool {
        self.actif
    }

    /// Sérialise un événement en une ligne JSON sur stdout.
    pub fn emit(&self, ev: &ToolEvent) {
        if !self.actif {
            return;
        }
        let _g = self.lock.lock().unwrap();
        let mut out = std::io::stdout().lock();
        if let Ok(s) = serde_json::to_string(ev) {
            let _ = writeln!(out, "{s}");
            let _ = out.flush();
        }
    }

    /// Ligne d'affichage humain (stderr en mode events, stdout sinon).
    pub fn println(&self, msg: &str) {
        let _g = self.lock.lock().unwrap();
        if self.actif {
            eprintln!("{msg}");
        } else {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{msg}");
            let _ = out.flush();
        }
    }

    /// Progression `\r` (idem : stderr en mode events).
    pub fn progress(&self, msg: &str) {
        let _g = self.lock.lock().unwrap();
        if self.actif {
            eprint!("\r{msg}   \r");
            let _ = std::io::stderr().flush();
        } else {
            let mut out = std::io::stdout().lock();
            let _ = write!(out, "\r{msg}   ");
            let _ = out.flush();
        }
    }

    /// Ligne "hit" : efface la ligne courante puis affiche.
    pub fn hit(&self, msg: &str) {
        let _g = self.lock.lock().unwrap();
        let cible_stderr = self.actif;
        if cible_stderr {
            eprintln!("\r{:120}\r{msg}", " ");
        } else {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "\r{:120}\r{msg}", " ");
            let _ = out.flush();
        }
    }

    pub fn log(&self, level: &str, msg: &str) {
        self.println(&format!("[{level}] {msg}"));
        self.emit(&ToolEvent::Log {
            level: level.into(),
            msg: msg.into(),
        });
    }
}
