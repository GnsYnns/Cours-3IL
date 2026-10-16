//! hash_crack — cassage de hash par dictionnaire (md5, sha1, sha256).
//!
//! Exemples :
//!   hash_crack --hash 5f4dcc3b5aa765d61d8327deb882cf99 -w mots.txt
//!   hash_crack --hashes-json hashs.json -a sha256 -w rockyou.txt
//!
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = arrêt propre.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "hash_crack",
    about = "Cassage de hash par dictionnaire multithreadé",
    version
)]
struct Args {
    /// Hash à casser (répétable).
    #[arg(long)]
    hash: Vec<String>,

    /// Hashs séparés par des virgules.
    #[arg(long)]
    hashes: Option<String>,

    /// Fichier JSON contenant des hash (tableau ou objets "hash").
    #[arg(long)]
    hashes_json: Option<String>,

    /// Algorithme : md5, sha1, sha256 (défaut: md5).
    #[arg(short = 'a', long, value_parser = ["md5", "sha1", "sha256"], default_value = "md5")]
    algo: String,

    /// Wordlist de mots de passe candidats.
    #[arg(short = 'w', long)]
    wordlist: String,

    /// JSON amont `{"mots":[…]}` — prime sur --wordlist.
    #[arg(long)]
    mots_json: Option<String>,

    /// Vitesse : lent, moyen, rapide (défaut: rapide).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "rapide")]
    vitesse: String,

    /// Nombre de threads personnalisé (0 = auto).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_crack.txt")]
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

    let algo = hash_crack::Algo::parse(&args.algo).unwrap();

    // --- Cibles : --hash + --hashes + --hashes-json ---
    let mut bruts = args.hash.clone();
    if let Some(liste) = &args.hashes {
        bruts.extend(liste.split(',').map(|s| s.trim().to_string()));
    }
    if let Some(f) = &args.hashes_json {
        match hash_crack::hashs_depuis_json(&PathBuf::from(f)) {
            Ok(mut hs) => bruts.append(&mut hs),
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        }
    }
    let hashs = match hash_crack::normaliser_hashs(&bruts, algo) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("[!] {e:#}");
            exit(2);
        }
    };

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
        None => match hash_crack::charger_wordlist(&PathBuf::from(&args.wordlist)) {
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

    let vitesse = Vitesse::parse(&args.vitesse).unwrap_or(Vitesse::Rapide);
    let delai = match vitesse {
        Vitesse::Lent => Duration::from_millis(50),
        _ => Duration::ZERO,
    };
    let threads = if args.threads > 0 {
        args.threads
    } else {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
    };

    let desc = format!(
        "{} hash {} | {} mots | {threads} threads",
        hashs.len(),
        algo.nom(),
        mots.len()
    );
    events.println(&format!("[*] hash_crack : {desc}"));

    let out = match hash_crack::executer(
        hash_crack::Params {
            algo,
            hashs: hashs.clone(),
            mots: std::sync::Arc::new(mots),
            desc,
            threads,
            delai,
            timeout: Duration::from_secs(2),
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

    // --- Sorties ---
    let nb = out.resultats.len();
    let file = hash_crack::crack_file(algo, &hashs, &out.resultats, out.scannes);
    let lignes: Vec<String> = file
        .resultats
        .iter()
        .map(|r| {
            if let Some(c) = &r.clair {
                format!("{}:{}:{}", r.algo, r.hash, c)
            } else {
                format!("{}:{}:NON-TROUVÉ", r.algo, r.hash)
            }
        })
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
        "\n[=] {} hash(s) cassé(s) sur {} | {} essais | sortie {}",
        nb,
        hashs.len(),
        out.scannes,
        json_out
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
