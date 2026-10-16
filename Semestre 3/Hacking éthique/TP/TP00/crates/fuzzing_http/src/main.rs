//! fuzzing_http — découverte de chemins HTTP par force brute (port Rust de TP03).
//!
//! Exemples :
//!   fuzzing_http --url http://10.72.200.75/
//!   fuzzing_http --url http://10.72.200.75/dvwa/ -x php,txt -c 200,301,302,403
//!   fuzzing_http --cibles-json resultats_ports.json -o resultats_fuzz.txt
//!   fuzzing_http --resume
//!
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = sauvegarde + arrêt.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use tp_common::Vitesse;
use tp_proto::PortsFile;

const CODES_DEFAUT: &str = "200-399,401,403,405,500";

#[derive(Parser)]
#[command(
    name = "fuzzing_http",
    about = "Fuzzing HTTP multithreadé - TP03 (Rust)",
    version
)]
struct Args {
    /// URL de base à fuzzer (ex: http://10.0.0.1/dvwa/).
    #[arg(long, conflicts_with = "cibles_json")]
    url: Option<String>,

    /// Fichier JSON de sortie de port_scan -> URLs web à fuzzer.
    #[arg(long)]
    cibles_json: Option<String>,

    /// Wordlist de chemins.
    #[arg(short = 'w', long)]
    wordlist: Option<String>,

    /// JSON amont `{"mots":[…]}` — prime sur --wordlist.
    #[arg(long)]
    mots_json: Option<String>,

    /// Extensions à tester : 'php,aspx,txt' (teste mot + mot.ext).
    #[arg(short = 'x', long, default_value = "")]
    extensions: String,

    /// Codes HTTP à garder : '200,301' ou plages '200-399'.
    #[arg(short = 'c', long, default_value = CODES_DEFAUT)]
    codes: String,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"])]
    vitesse: Option<String>,

    /// Nombre de threads personnalisé (surcharge --vitesse).
    #[arg(long)]
    threads: Option<usize>,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_fuzz.txt")]
    output: String,

    /// Fichier de sortie JSON (défaut: <output>.json).
    #[arg(long)]
    json: Option<String>,

    /// Ajoute les résultats au fichier de sortie au lieu de l'écraser.
    #[arg(long)]
    append: bool,

    /// Reprendre un scan interrompu (fichier d'état).
    #[arg(long, num_args = 0..=1, default_missing_value = "fuzzing_etat.json")]
    resume: Option<String>,

    /// Émet les événements NDJSON ("-" = stdout, pour le moteur).
    #[arg(long)]
    events: Option<String>,
}

/// Cherche la wordlist par défaut : cwd, à côté du binaire, conteneur.
fn wordlist_defaut() -> PathBuf {
    for c in [
        PathBuf::from("fuzz-Bo0oM.txt"),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("fuzz-Bo0oM.txt")))
            .unwrap_or_default(),
        PathBuf::from("/opt/wordlists/fuzz-Bo0oM.txt"),
    ] {
        if c.exists() {
            return c;
        }
    }
    PathBuf::from("fuzz-Bo0oM.txt")
}

#[allow(clippy::too_many_arguments)]
fn lancer(
    cible: fuzzing_http::http::Cible,
    url_origine: String,
    args: &Args,
    wordlist: &std::path::Path,
    mots_amont: Option<&[String]>,
    vitesse: Vitesse,
    events: bool,
    append: bool,
) -> i32 {
    let extensions: Vec<String> = args
        .extensions
        .split(',')
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .collect();
    let (taches, wl_label) = match mots_amont {
        Some(m) => (
            fuzzing_http::http::chemins_depuis_mots(m, &extensions),
            "mots amont".to_string(),
        ),
        None => match fuzzing_http::http::construire_chemins(wordlist, &extensions) {
            Ok(t) => (t, wordlist.display().to_string()),
            Err(e) => {
                eprintln!("[!] {e:#}");
                return 2;
            }
        },
    };
    let codes_ok = match fuzzing_http::http::parser_codes(&args.codes) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[!] {e:#}");
            return 2;
        }
    };
    let mut desc = format!(
        "{} | wordlist {} ({} chemins)",
        cible.url_base(),
        wl_label,
        taches.len()
    );
    if !args.extensions.is_empty() {
        desc += &format!(" | extensions : {}", args.extensions);
    }
    let json_out = args
        .json
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| fuzzing_http::fuzz::json_depuis_output(&args.output));

    match fuzzing_http::fuzz::executer(fuzzing_http::fuzz::Params {
        cible,
        url_origine,
        codes_spec: args.codes.clone(),
        taches,
        resultats_init: vec![],
        scannes_init: 0,
        codes_ok,
        desc,
        vitesse,
        threads: args.threads,
        append,
        output: PathBuf::from(&args.output),
        json_out,
        etat: fuzzing_http::fuzz::etat_defaut(),
        events,
        interactive: true,
    }) {
        Ok(b) if b.interrompu => 130,
        Ok(_) => 0,
        Err(e) => {
            eprintln!("[!] {e:#}");
            1
        }
    }
}

fn main() {
    let args = Args::parse();
    let events = args.events.as_deref() == Some("-");
    let vitesse = args
        .vitesse
        .as_deref()
        .and_then(Vitesse::parse)
        .unwrap_or(Vitesse::Moyen);
    let wordlist = args
        .wordlist
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(wordlist_defaut);

    if let Some(etat_path) = &args.resume {
        // --- Reprise d'un scan interrompu ---
        let etat: tp_common::etat::EtatScan<String, tp_proto::Chemin> =
            match tp_common::etat::EtatScan::charger(&PathBuf::from(etat_path)) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("[!] fichier d'état illisible : {e}");
                    exit(2);
                }
            };
        eprintln!(
            "[*] Reprise du scan du {} ({}/{} déjà scannés)",
            etat.date, etat.scannes, etat.total
        );
        let url = etat
            .extra
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let codes_spec = etat
            .extra
            .get("codes")
            .and_then(|v| v.as_str())
            .unwrap_or(CODES_DEFAUT)
            .to_string();
        let (cible, codes_ok) = match (
            fuzzing_http::http::parser_cible(&url),
            fuzzing_http::http::parser_codes(&codes_spec),
        ) {
            (Ok(c), Ok(k)) => (c, k),
            _ => {
                eprintln!("[!] état invalide (url/codes)");
                exit(2);
            }
        };
        let output = if args.output != "resultats_fuzz.txt" {
            PathBuf::from(&args.output)
        } else {
            PathBuf::from(&etat.sortie)
        };
        let json_out = args.json.clone().map(PathBuf::from).unwrap_or_else(|| {
            fuzzing_http::fuzz::json_depuis_output(&output.display().to_string())
        });
        match fuzzing_http::fuzz::executer(fuzzing_http::fuzz::Params {
            cible,
            url_origine: url,
            codes_spec,
            taches: etat.restantes,
            resultats_init: etat.resultats,
            scannes_init: etat.scannes,
            codes_ok,
            desc: "reprise de scan".into(),
            vitesse,
            threads: args.threads,
            append: true,
            output,
            json_out,
            etat: PathBuf::from(etat_path),
            events,
            interactive: true,
        }) {
            Ok(_) => return,
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(1);
            }
        }
    }

    // --- Cibles ---
    let urls: Vec<String> = if let Some(f) = &args.cibles_json {
        // Tolère un document foreach ({"item": <port|[ports]>}).
        let pf: PortsFile = match tp_proto::lire_json(&PathBuf::from(f)) {
            Ok(p) => p,
            Err(e) => {
                let brut = std::fs::read_to_string(f).unwrap_or_default();
                let v: serde_json::Value = serde_json::from_str(&brut).unwrap_or_default();
                let item = v.get("item").cloned().unwrap_or(v);
                if let Ok(p) = serde_json::from_value::<tp_proto::PortOuvert>(item.clone()) {
                    PortsFile {
                        tool: "foreach_item".into(),
                        date: String::new(),
                        ports: vec![p],
                    }
                } else if let Ok(ps) = serde_json::from_value::<Vec<tp_proto::PortOuvert>>(item) {
                    PortsFile {
                        tool: "foreach_item".into(),
                        date: String::new(),
                        ports: ps,
                    }
                } else {
                    eprintln!("[!] {e:#}");
                    exit(2);
                }
            }
        };
        let urls = fuzzing_http::http::urls_depuis_ports(&pf);
        if urls.is_empty() {
            eprintln!("[!] aucun port web dans '{f}' : fuzzing annulé.");
            exit(0);
        }
        urls
    } else if let Some(u) = &args.url {
        vec![u.clone()]
    } else {
        eprintln!("[!] précisez une cible : --url ou --cibles-json (ou --resume)");
        exit(2);
    };

    // --mots-json (wordlist générée en amont) prime sur --wordlist.
    let mots_amont: Option<Vec<String>> = match &args.mots_json {
        Some(f) => match tp_common::sortie::mots_depuis_fichier(&PathBuf::from(f)) {
            Ok(m) if !m.is_empty() => Some(m),
            Ok(_) => {
                eprintln!("[!] liste de mots vide : {f}");
                exit(2);
            }
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        },
        None => None,
    };
    if mots_amont.is_none() && !wordlist.exists() {
        eprintln!("[!] wordlist introuvable : {}", wordlist.display());
        exit(2);
    }

    let multi = urls.len() > 1;
    for (i, url) in urls.iter().enumerate() {
        let cible = match fuzzing_http::http::parser_cible(url) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        };
        if multi {
            eprintln!("\n--- Cible {}/{} : {} ---", i + 1, urls.len(), url);
        }
        let append = args.append || i > 0;
        let code = lancer(
            cible,
            url.clone(),
            &args,
            &wordlist,
            mots_amont.as_deref(),
            vitesse,
            events,
            append,
        );
        if code != 0 {
            exit(code);
        }
    }
}
