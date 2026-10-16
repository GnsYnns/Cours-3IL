//! vuln_scan — détection de vulnérabilités par signatures de versions.
//!
//! Exemples :
//!   vuln_scan --entree fingerprint.json --base vulns.json
//!   vuln_scan --entree ports.json --severite-min medium
//!
//! Pas de réseau : pure correspondance de signatures.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;

#[derive(Parser)]
#[command(
    name = "vuln_scan",
    about = "Détection de vulnérabilités par signatures de versions",
    version
)]
struct Args {
    /// Fichier(s) JSON amont (fingerprint, port_scan, crawler, collecte)
    /// — répétable pour fusionner plusieurs sources.
    #[arg(long, required = true)]
    entree: Vec<String>,

    /// Base de signatures JSON.
    #[arg(long, default_value = "/wordlists/vulns.json")]
    base: String,

    /// Sévérité minimale : info, low, medium, high, critical.
    #[arg(long, value_parser = ["info", "low", "medium", "high", "critical"], default_value = "info")]
    severite_min: String,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_vulns.txt")]
    output: String,

    /// Fichier de sortie JSON (défaut: <output>.json).
    #[arg(long)]
    json: Option<String>,

    /// Émet les événements NDJSON ("-" = stdout, pour le moteur).
    #[arg(long)]
    events: Option<String>,
}

fn main() {
    let args = Args::parse();
    let events_flag = args.events.as_deref() == Some("-");
    let events = tp_common::Emitter::new(events_flag);

    let mut docs = Vec::new();
    for f in &args.entree {
        let brut = match std::fs::read_to_string(f) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("[!] entrée illisible {f} : {e}");
                exit(2);
            }
        };
        match serde_json::from_str::<serde_json::Value>(&brut) {
            Ok(d) => docs.push(d),
            Err(e) => {
                eprintln!("[!] JSON amont invalide {f} : {e}");
                exit(2);
            }
        }
    }
    let sigs = match vuln_scan::charger_signatures(&PathBuf::from(&args.base)) {
        Ok(s) if !s.is_empty() => s,
        Ok(_) => {
            eprintln!("[!] base de signatures vide : {}", args.base);
            exit(2);
        }
        Err(e) => {
            eprintln!("[!] {e:#}");
            exit(2);
        }
    };
    events.println(&format!(
        "[*] vuln_scan : {} signature(s), seuil {}",
        sigs.len(),
        args.severite_min
    ));

    let out = vuln_scan::executer(&docs, &sigs, &args.severite_min, &events);
    let file = vuln_scan::vuln_file("vuln_scan", out.vulns.clone());
    let _ = tp_common::sortie::ecrire_sortie(
        &PathBuf::from(&args.output),
        false,
        vuln_scan::lignes_sortie(&out.vulns).iter(),
    );
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!(
        "\n[=] {} finding(s) | sortie {}",
        file.vulns.len(),
        json_out
    ));
    events.emit(&tp_proto::ToolEvent::Done {
        found: file.vulns.len() as u64,
        ms: out.duree.as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: false,
    });
}
