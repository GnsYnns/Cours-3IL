//! dns_enum — énumération de sous-domaines par dictionnaire.
//!
//! Exemples :
//!   dns_enum --domaine example.com -w sous-domaines.txt
//!   dns_enum --domaine cible.lab -w mots.txt --json sous.json
//!
//! Sortie au format sweep -> chaînable vers port_scan.
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = arrêt propre.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "dns_enum",
    about = "Énumération de sous-domaines par dictionnaire",
    version
)]
struct Args {
    /// Domaine à énumérer (ex: example.com).
    #[arg(long)]
    domaine: String,

    /// Wordlist de préfixes (www, mail, api…).
    #[arg(short = 'w', long)]
    wordlist: String,

    /// JSON amont `{"mots":[…]}` — prime sur --wordlist.
    #[arg(long)]
    mots_json: Option<String>,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "moyen")]
    vitesse: String,

    /// Nombre de threads (0 = auto).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_dns.txt")]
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

    let domaine = args.domaine.trim().trim_end_matches('.').to_string();
    if domaine.is_empty() {
        eprintln!("[!] domaine vide");
        exit(2);
    }

    // --mots-json (wordlist générée en amont) prime sur --wordlist.
    let mots = match &args.mots_json {
        Some(f) => match tp_common::sortie::mots_depuis_fichier(&PathBuf::from(f)) {
            Ok(m) if !m.is_empty() => m,
            Ok(_) => {
                eprintln!("[!] liste de mots vide : {f}");
                exit(2);
            }
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        },
        None => match dns_enum::charger_wordlist(&PathBuf::from(&args.wordlist)) {
            Ok(m) if !m.is_empty() => m,
            Ok(_) => {
                eprintln!("[!] wordlist vide : {}", args.wordlist);
                exit(2);
            }
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        },
    };

    let noms = dns_enum::sous_domaines(&mots, &domaine);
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

    let desc = format!("{domaine} | {} candidats | {threads} threads", noms.len());
    events.println(&format!("[*] dns_enum : {desc}"));

    let out = match dns_enum::executer(
        dns_enum::Params {
            domaine: domaine.clone(),
            noms,
            threads,
            delai,
            timeout: Duration::from_secs(3),
            desc,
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

    let nb = out.resultats.len();
    let file = dns_enum::sweep_file(&domaine, out.resultats);
    let lignes: Vec<String> = file
        .hotes
        .iter()
        .map(|h| format!("{}\t{}", h.ip, h.nom))
        .collect();
    let _ = tp_common::sortie::ecrire_sortie(&PathBuf::from(&args.output), false, lignes.iter());
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!(
        "\n[=] {} sous-domaine(s) résolu(s) pour {} | sortie {}",
        nb, domaine, json_out
    ));
    events.emit(&tp_proto::ToolEvent::Done {
        found: nb as u64,
        ms: out.duree.as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: out.interrompu,
    });
    exit(if out.interrompu { 130 } else { 0 });
}
