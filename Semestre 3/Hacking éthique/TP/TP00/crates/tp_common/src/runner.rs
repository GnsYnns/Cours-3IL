//! Moteur de scan générique : file de tâches + pool de workers +
//! boucle de progression. Utilise des threads scopés (emprunts autorisés).

use crate::control::Controle;
use crate::events::Emitter;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tp_proto::ToolEvent;

/// Configuration d'exécution d'un scan.
pub struct ScanConfig {
    /// Nom de l'outil (événements, messages).
    pub tool: String,
    /// Libellé des éléments trouvés pour la barre ("actifs", "ouverts"…).
    pub found_label: String,
    /// Nombre de threads workers.
    pub threads: usize,
    /// Timeout passé à la fonction de travail.
    pub timeout: Duration,
    /// Délai entre chaque tâche (mode lent).
    pub delai: Duration,
}

/// Résultat d'un `run_scan`.
pub struct ScanOutcome<T, R> {
    /// Résultats accumulés (ordre d'arrivée).
    pub resultats: Vec<R>,
    /// Nombre de tâches réellement traitées.
    pub scannes: u64,
    /// Tâches restantes non dépilées (arrêt prématuré).
    pub restantes: Vec<T>,
    /// Vrai si le scan a été interrompu avant la fin.
    pub interrompu: bool,
    /// Durée réelle d'exécution.
    pub duree: Duration,
}

/// Exécute `taches` sur `cfg.threads` workers.
///
/// - `worker(&tache, cfg)` → `Some(resultat)` si la tâche a produit un
///   résultat à conserver, `None` sinon.
/// - `on_hit(&resultat)` est appelé (sous verrou) pour chaque résultat :
///   affichage détaillé + événement `Hit` à la charge de l'appelant.
///
/// La boucle de progression tourne dans le thread appelant : barre
/// `\r` humaine via `events` + `ToolEvent::Progress` toutes les ~400 ms.
pub fn run_scan<T, R, F, H>(
    taches: Vec<T>,
    cfg: &ScanConfig,
    controle: &Controle,
    events: &Emitter,
    worker: F,
    on_hit: H,
) -> ScanOutcome<T, R>
where
    T: Send,
    R: Send,
    F: Fn(&T, &ScanConfig) -> Option<R> + Sync,
    H: FnMut(&R) + Send,
{
    let total = taches.len() as u64;
    let file = Mutex::new(VecDeque::from(taches));
    let resultats = Mutex::new(Vec::new());
    let hits = Mutex::new(on_hit);
    let fait = AtomicU64::new(0);
    let trouves = AtomicU64::new(0);
    let fin_workers = AtomicU64::new(0);

    let nb_threads = cfg.threads.clamp(1, file.lock().unwrap().len().max(1));
    let debut = Instant::now();

    std::thread::scope(|s| {
        // --- Workers ---
        for _ in 0..nb_threads {
            let file = &file;
            let resultats = &resultats;
            let hits = &hits;
            let fait = &fait;
            let trouves = &trouves;
            let fin_workers = &fin_workers;
            let worker = &worker;
            s.spawn(move || {
                loop {
                    while controle.en_pause() && !controle.doit_stop() {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    if controle.doit_stop() {
                        break;
                    }
                    let tache = file.lock().unwrap().pop_front();
                    let Some(tache) = tache else { break };
                    let r = worker(&tache, cfg);
                    if cfg.delai > Duration::ZERO {
                        std::thread::sleep(cfg.delai);
                    }
                    if let Some(r) = r {
                        let mut res = resultats.lock().unwrap();
                        res.push(r);
                        trouves.fetch_add(1, Ordering::Relaxed);
                        if let Some(r) = res.last() {
                            (hits.lock().unwrap())(r);
                        }
                    }
                    fait.fetch_add(1, Ordering::Relaxed);
                }
                fin_workers.fetch_add(1, Ordering::Relaxed);
            });
        }

        // --- Boucle de progression (thread appelant) ---
        let mut dernier_emit = Instant::now();
        loop {
            let fait_n = fait.load(Ordering::Relaxed);
            let trouves_n = trouves.load(Ordering::Relaxed);
            let pct = if total > 0 {
                fait_n as f64 / total as f64 * 100.0
            } else {
                100.0
            };
            let ecoule = debut.elapsed().as_secs_f64();
            let debit = if ecoule > 0.0 {
                fait_n as f64 / ecoule
            } else {
                0.0
            };
            let restant = if debit > 0.0 {
                ((total - fait_n) as f64 / debit) as u64
            } else {
                0
            };
            let rempli = (pct / 100.0 * 25.0) as usize;
            let barre = "#".repeat(rempli) + &"-".repeat(25 - rempli);
            let etat = if controle.en_pause() {
                "PAUSE"
            } else {
                "en cours"
            };
            events.progress(&format!(
                "[>] [{barre}] {pct:5.1}% | {fait_n}/{total} | \
                 {}: {trouves_n} | {debit:6.0}/s | \
                 reste ~{:02}:{:02} | {etat}",
                cfg.found_label,
                restant / 60,
                restant % 60
            ));
            if dernier_emit.elapsed() >= Duration::from_millis(400) {
                events.emit(&ToolEvent::Progress {
                    done: fait_n,
                    total,
                    found: trouves_n,
                });
                dernier_emit = Instant::now();
            }
            if fin_workers.load(Ordering::Relaxed) as usize == nb_threads {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });

    let mut file = file.into_inner().unwrap();
    let restantes: Vec<T> = file.drain(..).collect();
    let interrompu = !restantes.is_empty();
    let resultats = resultats.into_inner().unwrap();
    let scannes = fait.load(Ordering::Relaxed);

    ScanOutcome {
        resultats,
        scannes,
        restantes,
        interrompu,
        duree: debut.elapsed(),
    }
}
