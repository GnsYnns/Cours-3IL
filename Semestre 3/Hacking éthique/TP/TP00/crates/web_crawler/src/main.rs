//! web_crawler — extraction de liens depuis une page de départ.
//!
//! Exemples :
//!   web_crawler --url http://cible.lab/ --profondeur 1
//!   web_crawler --url http://cible.lab/ --max 50 --json crawl.json
//!
//! Pendant le crawl : Entrée = pause/reprise, Ctrl+C = arrêt propre.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "web_crawler",
    about = "Extraction de liens depuis une page web",
    version
)]
struct Args {
    /// URL de départ (ex: http://cible.lab/).
    #[arg(long)]
    url: String,

    /// Profondeur : 0 = page seule, 1 = + liens directs (défaut: 1).
    #[arg(long, default_value = "1")]
    profondeur: u32,

    /// Nombre max de pages visitées (défaut: 50).
    #[arg(long, default_value = "50")]
    max: usize,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "moyen")]
    vitesse: String,

    /// Nombre de threads (0 = auto).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_crawl.txt")]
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

    let url = args.url.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        eprintln!("[!] url invalide (http:// ou https:// attendu) : {url}");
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

    events.println(&format!(
        "[*] web_crawler : {url} | profondeur {} | max {} pages | {threads} threads",
        args.profondeur, args.max
    ));

    let out = match web_crawler::executer(
        web_crawler::Params {
            url: url.clone(),
            profondeur: args.profondeur,
            max_pages: args.max,
            threads,
            delai,
            timeout: Duration::from_secs(5),
        },
        &controle,
        &events,
    ) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[!] {e:#}");
            exit(1);
        }
    };

    let file = web_crawler::crawl_file(&url, out.pages.clone(), out.liens.clone());
    let _ = tp_common::sortie::ecrire_sortie(
        &PathBuf::from(&args.output),
        false,
        web_crawler::lignes_sortie(&url, &out.pages, &out.liens).iter(),
    );
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!(
        "\n[=] {} page(s), {} lien(s) | sortie {}",
        file.pages.len(),
        file.liens.len(),
        json_out
    ));
    events.emit(&tp_proto::ToolEvent::Done {
        found: file.pages.len() as u64,
        ms: out.duree.as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: out.interrompu,
    });
    exit(if out.interrompu { 130 } else { 0 });
}
