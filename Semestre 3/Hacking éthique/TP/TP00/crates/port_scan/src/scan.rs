//! Orchestration du scan : run_scan + état + sorties (txt et JSON).

use crate::hotes::Tache;
use crate::ports::scan_port;
use anyhow::Context;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tp_common::etat::{EtatScan, maintenant, maintenant_humain};
use tp_common::sortie::ecrire_sortie;
use tp_common::{Controle, Emitter, ScanConfig, Vitesse, run_scan};
use tp_proto::{PortOuvert, PortsFile, ToolEvent};

/// (threads, timeout, delai) selon la vitesse — comme TP02 Python.
pub fn preset(v: Vitesse) -> (usize, Duration, Duration) {
    match v {
        Vitesse::Lent => (10, Duration::from_secs_f64(2.0), Duration::from_millis(50)),
        Vitesse::Moyen => (50, Duration::from_secs_f64(1.0), Duration::ZERO),
        Vitesse::Rapide => (200, Duration::from_secs_f64(0.5), Duration::ZERO),
    }
}

/// Paramètres d'une exécution complète.
pub struct Params {
    pub taches: Vec<Tache>,
    /// Résultats déjà connus (reprise de scan).
    pub resultats_init: Vec<PortOuvert>,
    pub scannes_init: u64,
    pub desc: String,
    pub vitesse: Vitesse,
    pub threads: Option<usize>,
    pub output: PathBuf,
    pub json_out: PathBuf,
    pub etat: PathBuf,
    pub events: bool,
    /// Écoute stdin (désactivée dans les tests).
    pub interactive: bool,
}

/// Bilan d'une exécution.
pub struct Bilan {
    pub ouverts: usize,
    pub scannes: u64,
    pub interrompu: bool,
    pub output: PathBuf,
    pub json_out: PathBuf,
}

/// Tri des résultats : IP numérique puis port (comme le Python).
pub fn trier(resultats: &mut [PortOuvert]) {
    resultats.sort_by(|a, b| {
        let ia =
            a.ip.parse::<IpAddr>()
                .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED));
        let ib =
            b.ip.parse::<IpAddr>()
                .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED));
        (ia, a.port).cmp(&(ib, b.port))
    });
}

/// Lignes du fichier texte de sortie (format identique à TP02).
pub fn lignes_sortie(desc: &str, resultats: &[PortOuvert]) -> Vec<String> {
    let mut v = vec![
        format!("# Scan de ports - {}", maintenant_humain()),
        format!("# Cibles : {desc}"),
        format!("# Ports ouverts ({}) :", resultats.len()),
        format!(
            "# {:<15} | {:>5} | {:<12} | {:>9} | {:<32} | Banniere",
            "IP", "Port", "Service", "Latence", "Nom d hote"
        ),
    ];
    for h in resultats {
        let nom = if h.nom.is_empty() { "-" } else { &h.nom };
        let nom = &nom[..nom.len().min(32)];
        let lat = h
            .latence_ms
            .map(|l| format!("{l:>7.2}"))
            .unwrap_or("      ?".into());
        v.push(format!(
            "{:<16} | {:>5} | {:<12} | {lat} ms | {nom:<32} | {}",
            h.ip, h.port, h.service, h.banniere
        ));
    }
    v
}

/// Ligne d'affichage d'un port ouvert trouvé.
pub fn ligne_hit(h: &PortOuvert) -> String {
    let ban = if h.banniere.is_empty() {
        String::new()
    } else {
        format!(" | {}", &h.banniere[..h.banniere.len().min(40)])
    };
    let lat = h
        .latence_ms
        .map(|l| format!("{l:>7.2}"))
        .unwrap_or("      ?".into());
    format!(
        "[+] {:<15}:{:<5} | {:<12} | {lat} ms{ban}",
        h.ip, h.port, h.service
    )
}

/// Exécute le scan complet. Renvoie le bilan.
pub fn executer(params: Params) -> anyhow::Result<Bilan> {
    let controle = Controle::new();
    let events = Emitter::new(params.events);
    if params.interactive {
        controle.installer_ctrlc();
        controle.ecouter_stdin();
    }

    let (mut threads, timeout, delai) = preset(params.vitesse);
    if let Some(t) = params.threads {
        threads = t.max(1);
    }
    let total = params.scannes_init + params.taches.len() as u64;

    events.println(&format!("[*] Cibles      : {}", params.desc));
    events.println(&format!(
        "[*] Total       : {total} test(s) port(s) ({} déjà traités)",
        params.scannes_init
    ));
    events.println(&format!(
        "[*] Vitesse     : {threads} threads (timeout {}s)",
        timeout.as_secs_f64()
    ));
    events.println(&format!("[*] Sortie      : {}", params.output.display()));
    events.println("[*] Entrée = pause/reprise | Ctrl+C = sauvegarder et quitter");
    events.emit(&ToolEvent::Start {
        tool: "port_scan".into(),
        total,
        desc: params.desc.clone(),
    });

    let cfg = ScanConfig {
        tool: "port_scan".into(),
        found_label: "ouverts".into(),
        threads,
        timeout,
        delai,
    };

    let ev_hits = &events;
    let out = run_scan(
        params.taches,
        &cfg,
        &controle,
        &events,
        |t: &Tache, c: &ScanConfig| {
            let mut r = scan_port(&t.ip, t.port, c.timeout)?;
            r.nom = t.nom.clone();
            Some(r)
        },
        |r: &PortOuvert| {
            ev_hits.hit(&ligne_hit(r));
            if let Ok(data) = serde_json::to_value(r) {
                ev_hits.emit(&ToolEvent::Hit { data });
            }
        },
    );

    let mut resultats = params.resultats_init;
    resultats.extend(out.resultats);
    trier(&mut resultats);

    if out.interrompu {
        let etat = EtatScan {
            restantes: out.restantes,
            resultats: resultats.clone(),
            scannes: params.scannes_init + out.scannes,
            total,
            sortie: params.output.display().to_string(),
            vitesse: params.vitesse.nom().into(),
            extra: Default::default(),
            date: maintenant(),
        };
        etat.sauvegarder(&params.etat)?;
        events.println(&format!(
            "\n[*] État sauvegardé dans '{}' ({}/{} scannés). \
             Relancez avec : --resume",
            params.etat.display(),
            params.scannes_init + out.scannes,
            total
        ));
    } else {
        events.println("\n[*] Scan terminé.");
        if params.etat.exists() {
            let _ = std::fs::remove_file(&params.etat);
        }
    }

    // --- Sorties ---
    let append = out.interrompu || params.scannes_init > 0;
    ecrire_sortie(
        &params.output,
        append,
        lignes_sortie(&params.desc, &resultats),
    )
    .with_context(|| format!("écriture de {}", params.output.display()))?;
    events.println(&format!(
        "[*] Résultats écrits dans '{}'",
        params.output.display()
    ));
    let pj = PortsFile {
        tool: "port_scan".into(),
        date: maintenant(),
        ports: resultats.clone(),
    };
    let f = std::fs::File::create(&params.json_out)
        .with_context(|| format!("création de {}", params.json_out.display()))?;
    serde_json::to_writer_pretty(f, &pj)?;

    let lats: Vec<f64> = resultats.iter().filter_map(|h| h.latence_ms).collect();
    let moy = if lats.is_empty() {
        String::new()
    } else {
        format!(
            " | latence moy. : {:.1} ms",
            lats.iter().sum::<f64>() / lats.len() as f64
        )
    };
    let scannes_total = params.scannes_init + out.scannes;
    events.println(&format!(
        "[*] Bilan : {} port(s) ouvert(s) sur {scannes_total} testés.{moy}",
        resultats.len()
    ));
    events.emit(&ToolEvent::Done {
        found: resultats.len() as u64,
        ms: out.duree.as_millis() as u64,
        out: Some(params.output.display().to_string()),
        json_out: Some(params.json_out.display().to_string()),
        interrupted: out.interrompu,
    });

    Ok(Bilan {
        ouverts: resultats.len(),
        scannes: scannes_total,
        interrompu: out.interrompu,
        output: params.output,
        json_out: params.json_out,
    })
}

/// Chemin du fichier d'état par défaut.
pub fn etat_defaut() -> PathBuf {
    Path::new("port_scan_etat.json").to_path_buf()
}

/// Dérive le chemin JSON depuis `-o` (remplace l'extension).
pub fn json_depuis_output(output: &str) -> PathBuf {
    Path::new(output).with_extension("json")
}
