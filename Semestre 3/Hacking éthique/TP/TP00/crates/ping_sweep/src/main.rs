//! ping_sweep — balayage ping multithreadé (port Rust de TP01).
//!
//! Exemples :
//!   ping_sweep --ip 192.168.1.1
//!   ping_sweep --subnet 192.168.1.0/24
//!   ping_sweep --global 192.168.1.0/24 10.0.0.0/25
//!   ping_sweep --subnet 10.72.200.0/24 --vitesse rapide -o resultats.txt
//!   ping_sweep --resume
//!
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = sauvegarde + arrêt.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use tp_common::Vitesse;
use tp_common::net;

#[derive(Parser)]
#[command(
    name = "ping_sweep",
    about = "Balayage ping multithreadé - TP01 (Rust)",
    version
)]
struct Args {
    /// Scanner une IP précise.
    #[arg(long, conflicts_with_all = ["subnet", "global_scan"])]
    ip: Option<String>,

    /// Scanner un ou plusieurs sous-réseaux (CIDR).
    #[arg(long, num_args = 1.., conflicts_with_all = ["ip", "global_scan"])]
    subnet: Vec<String>,

    /// Mode global : plusieurs sous-réseaux.
    #[arg(long = "global", num_args = 1.., conflicts_with_all = ["ip", "subnet"])]
    global_scan: Vec<String>,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"])]
    vitesse: Option<String>,

    /// Nombre de threads personnalisé (surcharge --vitesse).
    #[arg(long)]
    threads: Option<usize>,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_ping.txt")]
    output: String,

    /// Fichier de sortie JSON (défaut: <output>.json).
    #[arg(long)]
    json: Option<String>,

    /// Ne pas résoudre les noms d'hôtes (DNS inverse).
    #[arg(long)]
    no_dns: bool,

    /// Reprendre un scan interrompu (fichier d'état).
    #[arg(long, num_args = 0..=1, default_missing_value = "ping_sweep_etat.json")]
    resume: Option<String>,

    /// Émet les événements NDJSON ("-" = stdout, pour le moteur).
    #[arg(long)]
    events: Option<String>,
}

fn main() {
    let args = Args::parse();
    let events = args.events.as_deref() == Some("-");

    if let Some(etat_path) = &args.resume {
        // --- Reprise d'un scan interrompu ---
        let etat: tp_common::etat::EtatScan<String, tp_proto::Hote> =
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
        let vitesse = args
            .vitesse
            .as_deref()
            .and_then(Vitesse::parse)
            .or_else(|| Vitesse::parse(&etat.vitesse))
            .unwrap_or(Vitesse::Moyen);
        let output = if args.output != "resultats_ping.txt" {
            PathBuf::from(&args.output)
        } else {
            PathBuf::from(&etat.sortie)
        };
        let json_out = args.json.map(PathBuf::from).unwrap_or_else(|| {
            ping_sweep::sweep::json_depuis_output(&output.display().to_string())
        });
        match ping_sweep::sweep::executer(ping_sweep::sweep::Params {
            cibles: etat.restantes,
            resultats_init: etat.resultats,
            scannes_init: etat.scannes,
            desc: "reprise de scan".into(),
            vitesse,
            threads: args.threads,
            dns: !args.no_dns,
            output,
            json_out,
            etat: PathBuf::from(etat_path),
            events,
            interactive: true,
        }) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(1);
            }
        }
        return;
    }

    // --- Scan normal ---
    let mut cidrs = args.subnet.clone();
    cidrs.extend(args.global_scan.clone());
    let mut specs = Vec::new();
    if let Some(ip) = &args.ip {
        specs.push(ip.clone());
    }
    specs.extend(cidrs.iter().cloned());
    if specs.is_empty() {
        eprintln!("[!] précisez une cible : --ip, --subnet ou --global (ou --resume)");
        exit(2);
    }
    let cibles = match net::cibles_mixtes(&specs) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[!] {e:#}");
            exit(2);
        }
    };
    let desc = if let Some(ip) = &args.ip {
        format!("IP {ip}")
    } else {
        cidrs.join(", ")
    };
    let vitesse = args
        .vitesse
        .as_deref()
        .and_then(Vitesse::parse)
        .unwrap_or(Vitesse::Moyen);
    let json_out = args
        .json
        .map(PathBuf::from)
        .unwrap_or_else(|| ping_sweep::sweep::json_depuis_output(&args.output));

    match ping_sweep::sweep::executer(ping_sweep::sweep::Params {
        cibles,
        resultats_init: vec![],
        scannes_init: 0,
        desc,
        vitesse,
        threads: args.threads,
        dns: !args.no_dns,
        output: PathBuf::from(&args.output),
        json_out,
        etat: ping_sweep::sweep::etat_defaut(),
        events,
        interactive: true,
    }) {
        Ok(b) if b.interrompu => exit(130),
        Ok(_) => {}
        Err(e) => {
            eprintln!("[!] {e:#}");
            exit(1);
        }
    }
}
