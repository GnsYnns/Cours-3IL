//! fingerprint — empreinte HTTP : status, serveur, titre, headers.
//!
//! Exemples :
//!   fingerprint --url http://cible.lab/
//!   fingerprint --cibles-json ports.json --json fp.json
//!
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = arrêt propre.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "fingerprint",
    about = "Empreinte HTTP : status, serveur, titre, headers",
    version
)]
struct Args {
    /// URL à sonder (ex: http://cible.lab/).
    #[arg(long, conflicts_with = "cibles_json")]
    url: Option<String>,

    /// Fichier JSON de sortie de port_scan -> URLs à sonder.
    #[arg(long)]
    cibles_json: Option<String>,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "moyen")]
    vitesse: String,

    /// Nombre de threads (0 = auto).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_fp.txt")]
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

    let urls: Vec<String> = if let Some(f) = &args.cibles_json {
        match fingerprint::lire_cibles_json(&PathBuf::from(f)) {
            Ok(u) if !u.is_empty() => u,
            Ok(_) => {
                eprintln!("[!] aucune cible dans {f}");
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
        eprintln!("[!] ni --url ni --cibles-json");
        exit(2);
    };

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
        "[*] fingerprint : {} cible(s) | {threads} threads",
        urls.len()
    ));

    let out = fingerprint::executer(
        fingerprint::Params {
            urls,
            threads,
            delai,
            timeout: Duration::from_secs(5),
        },
        &controle,
        &events,
    );

    let file = fingerprint::fingerprint_file(out.empreintes.clone());
    let _ = tp_common::sortie::ecrire_sortie(
        &PathBuf::from(&args.output),
        false,
        fingerprint::lignes_sortie(&out.empreintes).iter(),
    );
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!(
        "\n[=] {} empreinte(s) | sortie {}",
        file.empreintes.len(),
        json_out
    ));
    events.emit(&tp_proto::ToolEvent::Done {
        found: file.empreintes.len() as u64,
        ms: out.duree.as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: out.interrompu,
    });
    exit(if out.interrompu { 130 } else { 0 });
}
