//! brute_force — test d'authentification par dictionnaires croisés.
//!
//! Exemples :
//!   brute_force --cible 10.0.0.5 --service ftp -U users.txt -P pass.txt
//!   brute_force --cible http://lab.local/dvwa -s http-basic -U u.txt -P p.txt
//!
//! Usage labo uniquement : cibles autorisées / environnements de TP.
//! Pendant le scan : Entrée = pause/reprise, Ctrl+C = arrêt propre.

use clap::Parser;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;
use tp_common::Vitesse;

#[derive(Parser)]
#[command(
    name = "brute_force",
    about = "Brute force d'authentification (ftp, http-basic) — usage labo",
    version
)]
struct Args {
    /// Cible : hôte, hôte:port ou URL (http-basic).
    #[arg(long)]
    cible: String,

    /// Service : ftp, http-basic, http-form (défaut: ftp).
    #[arg(short = 's', long, value_parser = ["ftp", "http-basic", "http-form"], default_value = "ftp")]
    service: String,

    /// Port (0 = port par défaut du service).
    #[arg(long, default_value = "0")]
    port: u16,

    /// Fichier d'utilisateurs (un par ligne).
    #[arg(short = 'U', long)]
    users: String,

    /// Fichier de mots de passe (un par ligne) — requis sauf --mots-json.
    #[arg(short = 'P', long)]
    passwords: Option<String>,

    /// JSON amont `{"mots":[…]}` — prime sur --passwords.
    #[arg(long)]
    mots_json: Option<String>,

    /// Chemin du formulaire (http-form, si la cible n'a pas de page).
    #[arg(long, default_value = "/login.php")]
    chemin: String,

    /// Champ utilisateur du formulaire (http-form).
    #[arg(long, default_value = "username")]
    champ_user: String,

    /// Champ mot de passe du formulaire (http-form).
    #[arg(long, default_value = "password")]
    champ_pass: String,

    /// Texte de succès dans le corps (vide = redirection 3xx).
    #[arg(long, default_value = "")]
    marqueur: String,

    /// Vitesse : lent, moyen, rapide (défaut: moyen).
    #[arg(long, value_parser = ["lent", "moyen", "rapide"], default_value = "moyen")]
    vitesse: String,

    /// Nombre de threads (0 = auto, borné à 16 — politesse du service).
    #[arg(long, default_value = "0")]
    threads: usize,

    /// Fichier de sortie texte.
    #[arg(short = 'o', long, default_value = "resultats_brute.txt")]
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

    let service = brute_force::Service::parse(&args.service).unwrap();

    // Cible normalisée : ajoute le port par défaut si absent.
    let cible = if args.cible.starts_with("http") || args.cible.contains(':') {
        args.cible.clone()
    } else {
        let port = if args.port > 0 {
            args.port
        } else {
            service.port_defaut()
        };
        format!("{}:{port}", args.cible)
    };

    let users = match brute_force::charger_liste(&PathBuf::from(&args.users)) {
        Ok(u) if !u.is_empty() => u,
        _ => {
            eprintln!(
                "[!] liste d'utilisateurs vide ou introuvable : {}",
                args.users
            );
            exit(2);
        }
    };
    // --mots-json (wordlist générée en amont) prime sur --passwords.
    let passes = match &args.mots_json {
        Some(f) => match tp_common::sortie::mots_depuis_fichier(&PathBuf::from(f)) {
            Ok(p) if !p.is_empty() => p,
            Ok(_) => {
                eprintln!("[!] liste de mots vide : {f}");
                exit(2);
            }
            Err(e) => {
                eprintln!("[!] {e:#}");
                exit(2);
            }
        },
        None => match &args.passwords {
            Some(f) => match brute_force::charger_liste(&PathBuf::from(f)) {
                Ok(p) if !p.is_empty() => p,
                _ => {
                    eprintln!("[!] liste de mots de passe vide ou introuvable : {f}");
                    exit(2);
                }
            },
            None => {
                eprintln!("[!] --passwords requis (ou --mots-json)");
                exit(2);
            }
        },
    };

    // Options http-form : URL finale (cible page complète ou + chemin).
    let form = (service == brute_force::Service::HttpForm).then(|| brute_force::FormOpts {
        url: brute_force::url_form(&cible, &args.chemin),
        champ_u: args.champ_user.clone(),
        champ_p: args.champ_pass.clone(),
        marqueur: args.marqueur.clone(),
    });

    let vitesse = Vitesse::parse(&args.vitesse).unwrap_or(Vitesse::Moyen);
    let delai = match vitesse {
        Vitesse::Lent => Duration::from_millis(300),
        Vitesse::Moyen => Duration::from_millis(50),
        Vitesse::Rapide => Duration::from_millis(5),
    };
    let threads = if args.threads > 0 { args.threads } else { 8 }.min(16);

    let taches = brute_force::taches_brute(&users, &passes);
    let desc = format!(
        "{cible} ({}) | {} users × {} passes = {} essais | {threads} threads",
        service.nom(),
        users.len(),
        passes.len(),
        taches.len()
    );
    events.println(&format!("[*] brute_force : {desc}"));

    let out = match brute_force::executer(
        brute_force::Params {
            service,
            cible: cible.clone(),
            taches,
            threads,
            delai,
            timeout: Duration::from_secs(4),
            desc,
            form,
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
    let file = brute_force::brute_file(service, &cible, out.resultats, out.scannes);
    let lignes: Vec<String> = file
        .trouvees
        .iter()
        .map(|c| format!("{}:{}:{}", c.service, c.user, c.pass))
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
        "\n[=] {} identifiant(s) trouvé(s) sur {} | {} essais | sortie {}",
        nb, cible, out.scannes, json_out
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
