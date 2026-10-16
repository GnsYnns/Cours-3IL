//! vuln_web — sondes de vulnérabilités web actives (labo).
//!
//! Exemples :
//!   vuln_web --entree crawl.json --types sqli,xss
//!   vuln_web --url "http://cible.lab/?id=1"
//!
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = arrêt propre.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "vuln_web",
    about = "Sondes de vulnérabilités web (sqli, lfi, xss) — labo",
    version
)]
struct Args {
    /// URL à sonder (ex: http://cible.lab/?id=1).
    #[arg(long, conflicts_with = "entree")]
    url: Option<String>,

    /// Fichier JSON amont (crawl, fuzz, port_scan, collecte).
    #[arg(long)]
    entree: Option<String>,

    /// Types de sondes : sqli,lfi,xss (défaut: toutes).
    #[arg(long, default_value = "sqli,lfi,xss")]
    types: String,

    /// Nombre max d'URLs à sonder (défaut: 50).
    #[arg(long, default_value = "50")]
    max: usize,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "moyen")]
    vitesse: String,

    /// Nombre de threads (0 = auto).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_vulnweb.txt")]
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
    let controle = tp_common::Controle::new();
    controle.installer_ctrlc();

    let urls: Vec<String> = if let Some(f) = &args.entree {
        match vuln_web::lire_urls_json(&PathBuf::from(f)) {
            Ok(u) if !u.is_empty() => u,
            Ok(_) => {
                eprintln!("[!] aucune URL dans {f}");
                exit(2);
            }
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        }
    } else if let Some(u) = &args.url {
        let u = u.trim();
        if !(u.starts_with("http://") || u.starts_with("https://")) {
            eprintln!("[!] url invalide (http:// ou https:// attendu) : {u}");
            exit(2);
        }
        vec![u.to_string()]
    } else {
        eprintln!("[!] ni --url ni --entree");
        exit(2);
    };

    let types: Vec<String> = args
        .types
        .split(',')
        .map(|t| t.trim().to_lowercase())
        .filter(|t| vuln_web::TYPES.contains(&t.as_str()))
        .collect();
    if types.is_empty() {
        eprintln!("[!] aucun type de sonde valide (sqli,lfi,xss)");
        exit(2);
    }

    let vitesse = Vitesse::parse(&args.vitesse).unwrap_or(Vitesse::Moyen);
    let delai = match vitesse {
        Vitesse::Lent => Duration::from_millis(100),
        Vitesse::Moyen => Duration::from_millis(10),
        Vitesse::Rapide => Duration::ZERO,
    };
    let threads = if args.threads > 0 {
        args.threads
    } else {
        std::thread::available_parallelism()
            .map(|n| n.get() * 2)
            .unwrap_or(16)
            .min(32)
    };

    let out = vuln_web::executer(
        vuln_web::Params {
            urls,
            types,
            max_urls: args.max,
            threads,
            delai,
            timeout: Duration::from_secs(5),
        },
        &controle,
        &events,
    );

    let file = vuln_web::vuln_file(out.vulns.clone());
    let _ = tp_common::sortie::ecrire_sortie(
        &PathBuf::from(&args.output),
        false,
        vuln_web::lignes_sortie(&out.vulns).iter(),
    );
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!(
        "\n[=] {} vuln(s) web | sortie {}",
        file.vulns.len(),
        json_out
    ));
    events.emit(&tp_proto::ToolEvent::Done {
        found: file.vulns.len() as u64,
        ms: out.duree.as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: out.interrompu,
    });
    exit(if out.interrompu { 130 } else { 0 });
}
