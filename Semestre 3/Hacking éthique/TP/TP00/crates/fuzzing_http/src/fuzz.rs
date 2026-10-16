//! Orchestration du fuzzing : run_scan + état + sorties (txt et JSON).

use crate::http::{Cible, agent, requete};
use anyhow::Context;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tp_common::etat::{EtatScan, maintenant, maintenant_humain};
use tp_common::sortie::ecrire_sortie;
use tp_common::{Controle, Emitter, ScanConfig, Vitesse, run_scan};
use tp_proto::{Chemin, FuzzFile, ToolEvent};

/// (threads, timeout, delai) selon la vitesse — comme TP03 Python.
pub fn preset(v: Vitesse) -> (usize, Duration, Duration) {
    match v {
        Vitesse::Lent => (5, Duration::from_secs_f64(5.0), Duration::from_millis(200)),
        Vitesse::Moyen => (20, Duration::from_secs_f64(3.0), Duration::ZERO),
        Vitesse::Rapide => (60, Duration::from_secs_f64(2.0), Duration::ZERO),
    }
}

/// Paramètres d'une exécution sur UNE cible.
pub struct Params {
    pub cible: Cible,
    pub url_origine: String,
    pub codes_spec: String,
    pub taches: Vec<String>,
    /// Résultats déjà connus (reprise de scan).
    pub resultats_init: Vec<Chemin>,
    pub scannes_init: u64,
    pub codes_ok: std::collections::BTreeSet<u16>,
    pub desc: String,
    pub vitesse: Vitesse,
    pub threads: Option<usize>,
    pub append: bool,
    pub output: PathBuf,
    pub json_out: PathBuf,
    pub etat: PathBuf,
    pub events: bool,
    pub interactive: bool,
}

pub struct Bilan {
    pub trouves: usize,
    pub scannes: u64,
    pub interrompu: bool,
    pub output: PathBuf,
    pub json_out: PathBuf,
}

/// Tri : code HTTP puis chemin (comme le Python).
pub fn trier(resultats: &mut [Chemin]) {
    resultats.sort_by_key(|a| (a.code, a.chemin.clone()));
}

/// Lignes du fichier texte de sortie (format identique à TP03).
pub fn lignes_sortie(desc: &str, resultats: &[Chemin]) -> Vec<String> {
    let mut v = vec![
        format!("# Fuzzing HTTP - {}", maintenant_humain()),
        format!("# Cibles : {desc}"),
        format!("# Chemins trouvés ({}) :", resultats.len()),
        format!(
            "# {:<40} | {:>4} | {:>9} | Redirection",
            "Chemin", "Code", "Taille"
        ),
    ];
    for h in resultats {
        v.push(format!(
            "/{:<40} | {:>4} | {:>7} o | {}",
            h.chemin, h.code, h.taille, h.redirection
        ));
    }
    v
}

/// Ligne d'affichage d'un chemin trouvé.
pub fn ligne_hit(h: &Chemin) -> String {
    let redir = if h.redirection.is_empty() {
        String::new()
    } else {
        format!(" | -> {}", &h.redirection[..h.redirection.len().min(50)])
    };
    let chemin = &h.chemin[..h.chemin.len().min(35)];
    format!("[+] /{chemin:<35} | {} | {:>7} o{redir}", h.code, h.taille)
}

/// Exécute le fuzzing complet sur la cible. Renvoie le bilan.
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
        "[*] Total       : {total} requête(s) ({} déjà traitées)",
        params.scannes_init
    ));
    events.println(&format!(
        "[*] Vitesse     : {threads} threads (timeout {}s)",
        timeout.as_secs_f64()
    ));
    events.println(&format!(
        "[*] Codes       : {:?}",
        params.codes_ok.iter().collect::<Vec<_>>()
    ));
    events.println(&format!("[*] Sortie      : {}", params.output.display()));
    events.println("[*] Entrée = pause/reprise | Ctrl+C = sauvegarder et quitter");
    events.emit(&ToolEvent::Start {
        tool: "fuzzing_http".into(),
        total,
        desc: params.desc.clone(),
    });

    let cfg = ScanConfig {
        tool: "fuzzing_http".into(),
        found_label: "trouvés".into(),
        threads,
        timeout,
        delai,
    };

    let agent_http = agent(timeout);
    let ev_hits = &events;
    let out = run_scan(
        params.taches,
        &cfg,
        &controle,
        &events,
        |chemin: &String, _c: &ScanConfig| {
            let r = requete(&agent_http, &params.cible, chemin)?;
            params.codes_ok.contains(&r.code).then_some(r)
        },
        |r: &Chemin| {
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
        let mut extra = std::collections::BTreeMap::new();
        extra.insert("url".into(), params.url_origine.clone().into());
        extra.insert("codes".into(), params.codes_spec.clone().into());
        let etat = EtatScan {
            restantes: out.restantes,
            resultats: resultats.clone(),
            scannes: params.scannes_init + out.scannes,
            total,
            sortie: params.output.display().to_string(),
            vitesse: params.vitesse.nom().into(),
            extra,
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
    let append = params.append || out.interrompu || params.scannes_init > 0;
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
    let fj = FuzzFile {
        tool: "fuzzing_http".into(),
        date: maintenant(),
        url: params.url_origine.clone(),
        resultats: resultats.clone(),
    };
    // En mode append (multi-URL) : une ligne JSON par cible (NDJSON).
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(append)
        .truncate(!append)
        .write(true)
        .open(&params.json_out)
        .with_context(|| format!("création de {}", params.json_out.display()))?;
    if append {
        use std::io::Write;
        serde_json::to_writer(&mut f, &fj)?;
        writeln!(f)?;
    } else {
        serde_json::to_writer_pretty(f, &fj)?;
    }

    // Bilan : répartition par code HTTP
    let mut par_code: std::collections::BTreeMap<u16, usize> = Default::default();
    for h in &resultats {
        *par_code.entry(h.code).or_default() += 1;
    }
    let detail = par_code
        .iter()
        .map(|(c, n)| format!("{c}: {n}"))
        .collect::<Vec<_>>()
        .join(" | ");
    let scannes_total = params.scannes_init + out.scannes;
    let suffixe = if detail.is_empty() {
        String::new()
    } else {
        format!(" | {detail}")
    };
    events.println(&format!(
        "[*] Bilan : {} chemin(s) trouvé(s) sur {scannes_total} testés.{suffixe}",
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
        trouves: resultats.len(),
        scannes: scannes_total,
        interrompu: out.interrompu,
        output: params.output,
        json_out: params.json_out,
    })
}

/// Chemin du fichier d'état par défaut.
pub fn etat_defaut() -> PathBuf {
    Path::new("fuzzing_etat.json").to_path_buf()
}

/// Dérive le chemin JSON depuis `-o` (remplace l'extension).
pub fn json_depuis_output(output: &str) -> PathBuf {
    Path::new(output).with_extension("json")
}
