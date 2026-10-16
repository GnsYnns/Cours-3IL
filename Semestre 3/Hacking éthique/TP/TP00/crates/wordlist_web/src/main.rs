//! wordlist_web — wordlist par crawl d'un site (inspiré CeWL).
//!
//! Exemples :
//!   wordlist_web --url http://cible/ -w profondeur 1 -o mots.txt
//!   wordlist_web --entree crawl.json --emails --json mots.json

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "wordlist_web",
    about = "Génère une wordlist en crawlant un site web",
    version
)]
struct Args {
    /// URL de départ (ajoutée aux URLs de --entree).
    #[arg(long)]
    url: Option<String>,

    /// Fichier JSON amont contenant des URLs (crawler, fingerprint…).
    #[arg(long)]
    entree: Option<String>,

    /// Profondeur : 0 = pages données, 1 = + liens directs.
    #[arg(long, default_value = "1")]
    profondeur: u32,

    /// Longueur minimale des mots.
    #[arg(long, default_value = "3")]
    min_len: usize,

    /// Extrait aussi les e-mails (champ `emails` du JSON).
    #[arg(long)]
    emails: bool,

    /// Nombre max de mots conservés.
    #[arg(long, default_value = "500")]
    max: usize,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "moyen")]
    vitesse: String,

    /// Nombre de threads (0 = auto).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte (un mot par ligne).
    #[arg(short = 'o', long, default_value = "wordlist_web.txt")]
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

    let mut urls = Vec::new();
    if let Some(e) = &args.entree {
        match wordlist_web::lire_urls_json(&PathBuf::from(e)) {
            Ok(u) => urls.extend(u),
            Err(err) => {
                eprintln!("[!] {err:#}");
                exit(2);
            }
        }
    }
    if let Some(u) = &args.url {
        let u = u.trim().to_string();
        if !u.is_empty() {
            urls.push(u);
        }
    }
    urls.sort();
    urls.dedup();
    if urls.is_empty() {
        eprintln!("[!] aucune URL (--url ou --entree requis)");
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
            .map(|n| n.get() * 4)
            .unwrap_or(32)
            .min(64)
    };

    events.println(&format!(
        "[*] wordlist_web : {} url(s) | profondeur {} | min_len {}",
        urls.len(),
        args.profondeur,
        args.min_len
    ));

    let bilan = wordlist_web::executer(
        wordlist_web::Params {
            urls: urls.clone(),
            profondeur: args.profondeur,
            min_len: args.min_len,
            emails: args.emails,
            max: args.max,
            threads,
            delai,
            timeout: Duration::from_secs(10),
        },
        &controle,
        &events,
    );

    let nb = bilan.mots.len();
    let file = wordlist_web::wordlist_file(&urls.join(","), bilan.mots, bilan.emails);
    let lignes = wordlist_web::lignes_sortie(&file.mots, &file.emails);
    let _ = tp_common::sortie::ecrire_sortie(&PathBuf::from(&args.output), false, lignes.iter());
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!(
        "\n[=] {} mot(s) sur {} page(s) | sortie {}",
        nb, bilan.pages, json_out
    ));
    events.emit(&tp_proto::ToolEvent::Done {
        found: nb as u64,
        ms: bilan.duree.as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: bilan.interrompu,
    });
    exit(if bilan.interrompu { 130 } else { 0 });
}
