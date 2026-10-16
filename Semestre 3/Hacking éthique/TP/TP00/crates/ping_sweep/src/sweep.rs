//! Orchestration du ping sweep : run_scan + DNS + état + sorties.

use crate::ping::{ping, resoudre_noms};
use anyhow::Context;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tp_common::etat::{EtatScan, maintenant, maintenant_humain};
use tp_common::sortie::ecrire_sortie;
use tp_common::{Controle, Emitter, ScanConfig, Vitesse, run_scan};
use tp_proto::{Hote, SweepFile, ToolEvent};

/// (threads, timeout, delai) selon la vitesse — comme TP01 Python.
pub fn preset(v: Vitesse) -> (usize, Duration, Duration) {
    match v {
        Vitesse::Lent => (10, Duration::from_secs_f64(2.0), Duration::from_millis(50)),
        Vitesse::Moyen => (50, Duration::from_secs_f64(1.0), Duration::ZERO),
        Vitesse::Rapide => (200, Duration::from_secs_f64(1.0), Duration::ZERO),
    }
}

/// Paramètres d'une exécution complète.
pub struct Params {
    pub cibles: Vec<String>,
    /// Hôtes actifs déjà connus (reprise de scan).
    pub resultats_init: Vec<Hote>,
    pub scannes_init: u64,
    pub desc: String,
    pub vitesse: Vitesse,
    pub threads: Option<usize>,
    pub dns: bool,
    pub output: PathBuf,
    pub json_out: PathBuf,
    pub etat: PathBuf,
    pub events: bool,
    pub interactive: bool,
}

pub struct Bilan {
    pub actifs: usize,
    pub scannes: u64,
    pub interrompu: bool,
    pub output: PathBuf,
    pub json_out: PathBuf,
}

/// Tri par IP numérique (comme le Python).
pub fn trier(hotes: &mut [Hote]) {
    hotes.sort_by_key(|h| {
        h.ip.parse::<IpAddr>()
            .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
    });
}

/// Lignes du fichier texte de sortie (format identique à TP01).
pub fn lignes_sortie(desc: &str, hotes: &[Hote]) -> Vec<String> {
    let mut v = vec![
        format!("# Ping sweep - {}", maintenant_humain()),
        format!("# Cibles : {desc}"),
        format!("# Hôtes actifs ({}) :", hotes.len()),
        format!(
            "# {:<15} | {:<32} | {:>9} | {:>3} | OS probable",
            "IP", "Nom d hote", "Latence", "TTL"
        ),
    ];
    for h in hotes {
        let nom = if h.nom.is_empty() { "-" } else { &h.nom };
        let nom = &nom[..nom.len().min(32)];
        let lat = h
            .latence_ms
            .map(|l| format!("{l:>7.2}"))
            .unwrap_or("      ?".into());
        let ttl = h.ttl.map(|t| t.to_string()).unwrap_or("?".into());
        v.push(format!(
            "{:<16} | {nom:<32} | {lat} ms | {ttl:>3} | {}",
            h.ip, h.os
        ));
    }
    v
}

/// Ligne d'affichage d'un hôte actif trouvé.
pub fn ligne_hit(h: &Hote) -> String {
    let lat = h
        .latence_ms
        .map(|l| format!("{l:>8.2}"))
        .unwrap_or("       ?".into());
    let ttl = h.ttl.map(|t| t.to_string()).unwrap_or("?".into());
    format!("[+] {:<15} | {lat} ms | TTL {ttl:>3} | {}", h.ip, h.os)
}

/// Exécute le balayage complet. Renvoie le bilan.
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
    let total = params.scannes_init + params.cibles.len() as u64;

    events.println(&format!("[*] Cibles      : {}", params.desc));
    events.println(&format!(
        "[*] Total       : {total} hôte(s) à scanner ({} déjà traités)",
        params.scannes_init
    ));
    events.println(&format!(
        "[*] Vitesse     : {threads} threads (timeout {}s)",
        timeout.as_secs_f64()
    ));
    events.println(&format!("[*] Sortie      : {}", params.output.display()));
    events.println("[*] Entrée = pause/reprise | Ctrl+C = sauvegarder et quitter");
    events.emit(&ToolEvent::Start {
        tool: "ping_sweep".into(),
        total,
        desc: params.desc.clone(),
    });

    let cfg = ScanConfig {
        tool: "ping_sweep".into(),
        found_label: "actifs".into(),
        threads,
        timeout,
        delai,
    };

    let ev_hits = &events;
    let out = run_scan(
        params.cibles,
        &cfg,
        &controle,
        &events,
        |ip: &String, c: &ScanConfig| ping(ip, c.timeout),
        |h: &Hote| {
            ev_hits.hit(&ligne_hit(h));
            if let Ok(data) = serde_json::to_value(h) {
                ev_hits.emit(&ToolEvent::Hit { data });
            }
        },
    );

    let mut resultats = params.resultats_init;
    resultats.extend(out.resultats);

    if out.interrompu {
        let mut r = resultats.clone();
        trier(&mut r);
        let etat = EtatScan {
            restantes: out.restantes,
            resultats: r,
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

    // Résolution DNS inverse (sauf --no-dns)
    if params.dns && !resultats.is_empty() {
        events.println(&format!(
            "[*] Résolution DNS inverse de {} hôte(s)...",
            resultats.len()
        ));
        resoudre_noms(&mut resultats);
    }
    trier(&mut resultats);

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
    let sf = SweepFile {
        tool: "ping_sweep".into(),
        date: maintenant(),
        hotes: resultats.clone(),
    };
    let f = std::fs::File::create(&params.json_out)
        .with_context(|| format!("création de {}", params.json_out.display()))?;
    serde_json::to_writer_pretty(f, &sf)?;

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
        "[*] Bilan : {} hôte(s) actif(s) sur {scannes_total} scannés.{moy}",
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
        actifs: resultats.len(),
        scannes: scannes_total,
        interrompu: out.interrompu,
        output: params.output,
        json_out: params.json_out,
    })
}

/// Chemin du fichier d'état par défaut.
pub fn etat_defaut() -> PathBuf {
    Path::new("ping_sweep_etat.json").to_path_buf()
}

/// Dérive le chemin JSON depuis `-o` (remplace l'extension).
pub fn json_depuis_output(output: &str) -> PathBuf {
    Path::new(output).with_extension("json")
}
