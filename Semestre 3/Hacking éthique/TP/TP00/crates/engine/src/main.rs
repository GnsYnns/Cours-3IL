//! tp-engine — moteur d'exécution de pipelines (acteurs Tokio + API).
//!
//!   tp-engine --bind 0.0.0.0:8080 --data /data --tools /opt/tp/bin
//!
//! API :
//!   GET    /api/specs                     types de nœuds (ports, params)
//!   GET    /api/pipelines                 liste des pipelines
//!   POST   /api/pipelines                 sauvegarde (validée) d'une pipeline
//!   GET    /api/pipelines/{nom}           lecture
//!   DELETE /api/pipelines/{nom}           suppression
//!   POST   /api/runs                      lance { name } ou { pipeline }
//!   GET    /api/runs                      liste des exécutions
//!   GET    /api/runs/{id}                 état d'une exécution
//!   POST   /api/runs/{id}/stop            arrêt propre
//!   POST   /api/nodes/{run}/{node}/pause  pause d'un nœud
//!   POST   /api/nodes/{run}/{node}/resume reprise d'un nœud
//!   GET    /ws                            flux d'événements temps réel

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "tp-engine", about = "Moteur de pipelines - TP00", version)]
struct Args {
    /// Adresse d'écoute de l'API.
    #[arg(long, default_value = "0.0.0.0:8080")]
    bind: String,

    /// Répertoire des données (pipelines, runs, états).
    #[arg(long, default_value = "data")]
    data: PathBuf,

    /// Répertoire contenant les binaires des outils
    /// (défaut : à côté de tp-engine, sinon PATH).
    #[arg(long)]
    tools: Option<PathBuf>,

    /// Répertoire des wordlists (upload/édition via l'API).
    #[arg(long, default_value = "wordlists")]
    wordlists: PathBuf,

    /// Répertoire des exploits (upload/édition via l'API).
    #[arg(long, default_value = "exploits")]
    exploits: PathBuf,

    /// Répertoire de pipelines d'exemple à importer au démarrage
    /// (sans écraser les pipelines existantes du même nom).
    #[arg(long)]
    exemples: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let tools = args
        .tools
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        })
        .unwrap_or_default();

    if let Some(dir) = &args.exemples {
        let n = engine::store::Store::new(args.data.clone()).semer_depuis(dir);
        if n > 0 {
            eprintln!(
                "[*] {n} pipeline(s) d'exemple importée(s) depuis {}",
                dir.display()
            );
        }
    }

    let engine = engine::Engine::demarrer(args.data.clone(), tools.clone());
    let app = engine::api::router_complet(engine, args.wordlists.clone(), args.exploits.clone());

    let listener = tokio::net::TcpListener::bind(&args.bind).await?;
    eprintln!("[*] tp-engine écoute sur {}", args.bind);
    eprintln!("[*] données : {}", args.data.display());
    eprintln!("[*] outils  : {}", tools.display());
    eprintln!("[*] wordlists : {}", args.wordlists.display());
    eprintln!("[*] exploits  : {}", args.exploits.display());
    axum::serve(listener, app).await?;
    Ok(())
}
