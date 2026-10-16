//! port_scan — scan de ports TCP multithreadé (port Rust de TP02).
//!
//! Exemples :
//!   port_scan --ip 10.72.200.1
//!   port_scan --ip 10.72.200.1 --ports 22,80,443,8000-8100
//!   port_scan --hotes resultats_sweep.txt --ports web
//!   port_scan --hotes-json resultats_sweep.json --ports web
//!   port_scan --subnet 10.72.200.0/24 --ports tous --vitesse rapide
//!   port_scan --resume
//!
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = sauvegarde + arrêt.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "port_scan",
    about = "Scan de ports TCP multithreadé - TP02 (Rust)",
    version
)]
struct Args {
    /// Scanner une IP précise.
    #[arg(long, conflicts_with_all = ["subnet", "global_scan", "hotes", "hotes_json"])]
    ip: Option<String>,

    /// Scanner un ou plusieurs sous-réseaux (CIDR).
    #[arg(long, num_args = 1.., conflicts_with_all = ["ip", "global_scan", "hotes", "hotes_json"])]
    subnet: Vec<String>,

    /// Mode global : plusieurs sous-réseaux.
    #[arg(long = "global", num_args = 1.., conflicts_with_all = ["ip", "subnet", "hotes", "hotes_json"])]
    global_scan: Vec<String>,

    /// Fichier texte de sortie de ping_sweep (hôtes actifs).
    #[arg(long)]
    hotes: Option<String>,

    /// Fichier JSON de sortie de ping_sweep (chaînage pipeline).
    #[arg(long)]
    hotes_json: Option<String>,

    /// Ports à scanner : 'commun', 'tous', catégories (web, acces, bdd,
    /// mail, fichiers, dns), liste '22,80' ou plages '1-1024'.
    #[arg(long, default_value = "commun")]
    ports: String,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"])]
    vitesse: Option<String>,

    /// Nombre de threads personnalisé (surcharge --vitesse).
    #[arg(long)]
    threads: Option<usize>,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_ports.txt")]
    output: String,

    /// Fichier de sortie JSON (défaut: <output>.json).
    #[arg(long)]
    json: Option<String>,

    /// Reprendre un scan interrompu (fichier d'état).
    #[arg(long, num_args = 0..=1, default_missing_value = "port_scan_etat.json")]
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
        let etat: tp_common::etat::EtatScan<port_scan::hotes::Tache, tp_proto::PortOuvert> =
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
        let output = if args.output != "resultats_ports.txt" {
            PathBuf::from(&args.output)
        } else {
            PathBuf::from(&etat.sortie)
        };
        let json_out = args
            .json
            .map(PathBuf::from)
            .unwrap_or_else(|| port_scan::scan::json_depuis_output(&output.display().to_string()));
        match port_scan::scan::executer(port_scan::scan::Params {
            taches: etat.restantes,
            resultats_init: etat.resultats,
            scannes_init: etat.scannes,
            desc: "reprise de scan".into(),
            vitesse,
            threads: args.threads,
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
    let (hotes, desc) =
        match port_scan::hotes::construire_hotes(&args.ip, &cidrs, &args.hotes, &args.hotes_json) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        };
    let ports = match port_scan::ports::parser_ports(&args.ports) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[!] {e:#}");
            exit(2);
        }
    };
    let desc = format!("{desc} | ports : {} ({})", args.ports, ports.len());
    let taches = port_scan::hotes::construire_taches(&hotes, &ports);
    let vitesse = args
        .vitesse
        .as_deref()
        .and_then(Vitesse::parse)
        .unwrap_or(Vitesse::Moyen);
    let json_out = args
        .json
        .map(PathBuf::from)
        .unwrap_or_else(|| port_scan::scan::json_depuis_output(&args.output));

    match port_scan::scan::executer(port_scan::scan::Params {
        taches,
        resultats_init: vec![],
        scannes_init: 0,
        desc,
        vitesse,
        threads: args.threads,
        output: PathBuf::from(&args.output),
        json_out,
        etat: port_scan::scan::etat_defaut(),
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
