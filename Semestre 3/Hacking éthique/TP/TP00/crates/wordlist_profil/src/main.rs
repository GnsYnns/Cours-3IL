//! wordlist_profil — candidats mots de passe par profil (inspiré CUPP).
//!
//! Exemples :
//!   wordlist_profil --mots "alice,durand,chat" --dates 12041990 --leet
//!   wordlist_profil --entree mots_web.json --mots "admin" -o profil.txt

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "wordlist_profil",
    about = "Génère une wordlist à partir d'un profil de cible (CUPP)",
    version
)]
struct Args {
    /// Mots du profil séparés par des virgules
    /// (prénom, nom, surnom, animal, ville, entreprise…).
    #[arg(long, default_value = "")]
    mots: String,

    /// Dates séparées par des virgules (jjmmaaaa ou aaaa).
    #[arg(long, default_value = "")]
    dates: String,

    /// Active les variantes leet (a4 e3 i1 o0 s5 t7).
    #[arg(long)]
    leet: bool,

    /// Plage d'années de suffixe (ex. 1980-2030, vide = off).
    #[arg(long, default_value = "")]
    annees: String,

    /// Suffixes numériques 0..n (0 = aucun).
    #[arg(long, default_value = "99")]
    nums: u32,

    /// Nombre max de candidats.
    #[arg(long, default_value = "20000")]
    max: usize,

    /// Fichier JSON amont (`mots` fusionnés dans le profil).
    #[arg(long)]
    entree: Option<String>,

    /// Fichier de sortie texte (un mot par ligne).
    #[arg(short = 'o', long, default_value = "wordlist_profil.txt")]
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
    let debut = Instant::now();

    let mut mots: Vec<String> = args
        .mots
        .split(',')
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty())
        .collect();
    if let Some(e) = &args.entree {
        match tp_common::sortie::mots_depuis_fichier(&PathBuf::from(e)) {
            Ok(m) => mots.extend(m),
            Err(err) => {
                eprintln!("[!] {err:#}");
                exit(2);
            }
        }
    }
    mots.sort();
    mots.dedup();
    if mots.is_empty() {
        eprintln!("[!] aucun mot de profil (--mots ou --entree requis)");
        exit(2);
    }

    let dates: Vec<String> = args
        .dates
        .split(',')
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .collect();
    let annees = wordlist_profil::plage_annees(&args.annees);
    if !args.annees.trim().is_empty() && annees.is_empty() {
        eprintln!("[!] plage d'années invalide : {}", args.annees);
        exit(2);
    }

    let candidats =
        wordlist_profil::generer(&mots, &dates, &annees, args.nums, args.leet, args.max);
    let nb = candidats.len();
    let tronque = nb >= args.max;
    events.println(&format!(
        "[*] wordlist_profil : {} mot(s) de base → {nb} candidat(s){}",
        mots.len(),
        if tronque { " (cap max atteint)" } else { "" }
    ));

    let source = mots.join(",");
    let file = wordlist_profil::wordlist_file(&source, candidats);
    let lignes = wordlist_profil::lignes_sortie(&file.mots);
    let _ = tp_common::sortie::ecrire_sortie(&PathBuf::from(&args.output), false, lignes.iter());
    let json_out = args
        .json
        .clone()
        .unwrap_or_else(|| format!("{}.json", args.output.trim_end_matches(".txt")));
    if let Ok(f) = std::fs::File::create(&json_out) {
        let _ = serde_json::to_writer_pretty(f, &file);
    }

    events.println(&format!("\n[=] {nb} candidat(s) | sortie {json_out}"));
    events.emit(&tp_proto::ToolEvent::Done {
        found: nb as u64,
        ms: debut.elapsed().as_millis() as u64,
        out: Some(args.output.clone()),
        json_out: Some(json_out),
        interrupted: false,
    });
}
