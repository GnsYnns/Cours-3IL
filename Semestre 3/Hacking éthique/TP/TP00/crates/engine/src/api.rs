//! API REST + WebSocket du moteur.

use crate::actors::{Command, Engine, RunInfo};
use crate::store::Store;
use axum::body::Body;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{Json, Response};
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::oneshot;
use tp_proto::model::Pipeline;

#[derive(Clone)]
pub struct AppState {
    pub engine: Engine,
    pub store: Arc<Store>,
    /// Répertoire des wordlists (upload/édition depuis l'IHM).
    pub wordlists: std::path::PathBuf,
    /// Répertoire des exploits (upload/édition depuis l'IHM).
    pub exploits: std::path::PathBuf,
}

/// Construit le routeur axum complet.
pub fn router(engine: Engine, wordlists: std::path::PathBuf) -> axum::Router {
    router_complet(engine, wordlists, std::path::PathBuf::from("exploits"))
}

/// Routeur avec répertoires explicites.
pub fn router_complet(
    engine: Engine,
    wordlists: std::path::PathBuf,
    exploits: std::path::PathBuf,
) -> axum::Router {
    let store = Arc::new(Store::new(engine.data_dir.clone()));
    router_avec_store(AppState {
        engine,
        store,
        wordlists,
        exploits,
    })
}

pub fn router_avec_store(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/api/pipelines", get(liste_pipelines).post(sauver_pipeline))
        .route(
            "/api/pipelines/{nom}",
            get(lire_pipeline).delete(supprimer_pipeline),
        )
        .route("/api/runs", get(liste_runs).post(lancer_run))
        .route("/api/runs/{id}", get(info_run))
        .route("/api/runs/{id}/stop", post(stop_run))
        .route("/api/runs/{id}/files/{node}", get(fichier_run))
        .route("/api/nodes/{run_id}/{node_id}/pause", post(pause_node))
        .route("/api/nodes/{run_id}/{node_id}/resume", post(resume_node))
        .route("/api/specs", get(specs_noeuds))
        .route("/api/wordlists", get(liste_wordlists))
        .route(
            "/api/wordlists/{nom}",
            get(lire_wordlist)
                .put(ecrire_wordlist)
                .delete(supprimer_wordlist),
        )
        .route("/api/exploits", get(liste_exploits))
        .route(
            "/api/exploits/{nom}",
            get(lire_exploit)
                .put(ecrire_exploit)
                .delete(supprimer_exploit),
        )
        .route("/ws", get(ws_handler))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Pipelines
// ---------------------------------------------------------------------------

async fn liste_pipelines(State(s): State<AppState>) -> Json<Vec<String>> {
    Json(s.store.lister())
}

async fn sauver_pipeline(
    State(s): State<AppState>,
    Json(p): Json<Pipeline>,
) -> Result<Json<Pipeline>, (StatusCode, String)> {
    // Valide avant de persister.
    let erreurs: Vec<String> = tp_proto::validate::validate(&p)
        .iter()
        .map(|e| e.to_string())
        .collect();
    if !erreurs.is_empty() {
        return Err((StatusCode::BAD_REQUEST, erreurs.join("; ")));
    }
    s.store
        .sauvegarder(&p)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("{e:#}")))?;
    Ok(Json(p))
}

async fn lire_pipeline(
    State(s): State<AppState>,
    Path(nom): Path<String>,
) -> Result<Json<Pipeline>, StatusCode> {
    s.store
        .charger(&nom)
        .map(Json)
        .map_err(|_| StatusCode::NOT_FOUND)
}

async fn supprimer_pipeline(State(s): State<AppState>, Path(nom): Path<String>) -> StatusCode {
    match s.store.supprimer(&nom) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::NOT_FOUND,
    }
}

// ---------------------------------------------------------------------------
// Fichiers gérés (wordlists / exploits — upload/édition depuis l'IHM)
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct WordlistInfo {
    pub nom: String,
    pub taille: u64,
}

/// Nom de fichier sûr : `mots.txt`, `ma-liste_2.txt`, …
/// (lettres/chiffres/`.-_`, pas de `/` ni de `..`, pas caché).
pub fn nom_wordlist_ok(nom: &str) -> bool {
    !nom.is_empty()
        && nom.len() <= 128
        && !nom.starts_with('.')
        && nom != ".."
        && nom
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn lister_dir(dir: &std::path::Path) -> Result<Vec<WordlistInfo>, StatusCode> {
    let mut out = Vec::new();
    let rd = std::fs::read_dir(dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    for e in rd.flatten() {
        if let Ok(m) = e.metadata()
            && m.is_file()
        {
            out.push(WordlistInfo {
                nom: e.file_name().to_string_lossy().into_owned(),
                taille: m.len(),
            });
        }
    }
    out.sort_by(|a, b| a.nom.cmp(&b.nom));
    Ok(out)
}

fn lire_dans(dir: &std::path::Path, nom: &str) -> Result<Response, StatusCode> {
    if !nom_wordlist_ok(nom) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let corps = std::fs::read_to_string(dir.join(nom)).map_err(|_| StatusCode::NOT_FOUND)?;
    Response::builder()
        .header("content-type", "text/plain; charset=utf-8")
        .body(Body::from(corps))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn ecrire_dans(dir: &std::path::Path, nom: &str, corps: &str) -> StatusCode {
    if !nom_wordlist_ok(nom) {
        return StatusCode::BAD_REQUEST;
    }
    match std::fs::create_dir_all(dir).and_then(|_| std::fs::write(dir.join(nom), corps)) {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

fn supprimer_dans(dir: &std::path::Path, nom: &str) -> StatusCode {
    if !nom_wordlist_ok(nom) {
        return StatusCode::BAD_REQUEST;
    }
    match std::fs::remove_file(dir.join(nom)) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::NOT_FOUND,
    }
}

async fn liste_wordlists(State(s): State<AppState>) -> Result<Json<Vec<WordlistInfo>>, StatusCode> {
    lister_dir(&s.wordlists).map(Json)
}

async fn lire_wordlist(
    State(s): State<AppState>,
    Path(nom): Path<String>,
) -> Result<Response, StatusCode> {
    lire_dans(&s.wordlists, &nom)
}

async fn ecrire_wordlist(
    State(s): State<AppState>,
    Path(nom): Path<String>,
    corps: String,
) -> StatusCode {
    ecrire_dans(&s.wordlists, &nom, &corps)
}

async fn supprimer_wordlist(State(s): State<AppState>, Path(nom): Path<String>) -> StatusCode {
    supprimer_dans(&s.wordlists, &nom)
}

async fn liste_exploits(State(s): State<AppState>) -> Result<Json<Vec<WordlistInfo>>, StatusCode> {
    lister_dir(&s.exploits).map(Json)
}

async fn lire_exploit(
    State(s): State<AppState>,
    Path(nom): Path<String>,
) -> Result<Response, StatusCode> {
    lire_dans(&s.exploits, &nom)
}

async fn ecrire_exploit(
    State(s): State<AppState>,
    Path(nom): Path<String>,
    corps: String,
) -> StatusCode {
    ecrire_dans(&s.exploits, &nom, &corps)
}

async fn supprimer_exploit(State(s): State<AppState>, Path(nom): Path<String>) -> StatusCode {
    supprimer_dans(&s.exploits, &nom)
}

// ---------------------------------------------------------------------------
// Runs
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct RunRequest {
    /// Nom d'une pipeline sauvegardée…
    pub name: Option<String>,
    /// …ou définition complète embarquée.
    pub pipeline: Option<Pipeline>,
}

#[derive(Serialize)]
pub struct RunResponse {
    pub run_id: String,
}

async fn lancer_run(
    State(s): State<AppState>,
    Json(req): Json<RunRequest>,
) -> Result<Json<RunResponse>, (StatusCode, String)> {
    let pipeline = if let Some(p) = req.pipeline {
        p
    } else if let Some(nom) = req.name {
        s.store
            .charger(&nom)
            .map_err(|e| (StatusCode::NOT_FOUND, format!("{e:#}")))?
    } else {
        return Err((StatusCode::BAD_REQUEST, "name ou pipeline requis".into()));
    };
    let (tx, rx) = oneshot::channel();
    s.engine
        .tx
        .send(Command::Lancer {
            pipeline,
            reply: tx,
        })
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "moteur arrêté".into()))?;
    match rx.await {
        Ok(Ok(run_id)) => Ok(Json(RunResponse { run_id })),
        Ok(Err(e)) => Err((StatusCode::BAD_REQUEST, e)),
        Err(_) => Err((StatusCode::INTERNAL_SERVER_ERROR, "moteur muet".into())),
    }
}

async fn info_run(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<RunInfo>, StatusCode> {
    let (tx, rx) = oneshot::channel();
    let _ = s
        .engine
        .tx
        .send(Command::InfoRun {
            run_id: id.clone(),
            reply: tx,
        })
        .await;
    if let Ok(Some(info)) = rx.await {
        return Ok(Json(info));
    }
    // Repli : historique sur disque.
    s.store
        .charger_run(&id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn liste_runs(State(s): State<AppState>) -> Json<Vec<RunInfo>> {
    let (tx, rx) = oneshot::channel();
    let _ = s.engine.tx.send(Command::ListeRuns { reply: tx }).await;
    let mut v = rx.await.unwrap_or_default();
    // Complète avec l'historique disque des runs terminés.
    let mut vus: std::collections::HashSet<String> = v.iter().map(|r| r.id.clone()).collect();
    for r in s.store.lister_runs() {
        if vus.insert(r.id.clone()) {
            v.push(r);
        }
    }
    v.sort_by(|a, b| b.started.cmp(&a.started));
    Json(v)
}

async fn stop_run(State(s): State<AppState>, Path(id): Path<String>) -> StatusCode {
    let _ = s.engine.tx.send(Command::Stopper { run_id: id }).await;
    StatusCode::ACCEPTED
}

// ---------------------------------------------------------------------------
// Artefacts des nœuds (téléchargement)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct FileQuery {
    /// `json` (défaut) ou `txt`.
    ext: Option<String>,
}

/// `GET /api/runs/{id}/files/{node}?ext=json|txt` : sert le fichier de
/// sortie du nœud en pièce jointe téléchargeable.
async fn fichier_run(
    State(s): State<AppState>,
    Path((run, node)): Path<(String, String)>,
    Query(q): Query<FileQuery>,
) -> Result<Response, StatusCode> {
    let ext = q.ext.unwrap_or_else(|| "json".into());
    let p = s
        .store
        .fichier_run_node(&run, &node, &ext)
        .ok_or(StatusCode::NOT_FOUND)?;
    let body = tokio::fs::read(&p)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let ct = if ext == "json" {
        "application/json"
    } else {
        "text/plain"
    };
    let nom = format!("{run}-{node}.{ext}");
    Response::builder()
        .header("content-type", ct)
        .header(
            "content-disposition",
            format!("attachment; filename=\"{nom}\""),
        )
        .body(Body::from(body))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Deserialize)]
pub struct NodePath {
    run_id: String,
    node_id: String,
}

async fn pause_node(State(s): State<AppState>, Path(p): Path<NodePath>) -> StatusCode {
    let _ = s
        .engine
        .tx
        .send(Command::PauseNode {
            run_id: p.run_id,
            node_id: p.node_id,
        })
        .await;
    StatusCode::ACCEPTED
}

async fn resume_node(State(s): State<AppState>, Path(p): Path<NodePath>) -> StatusCode {
    let _ = s
        .engine
        .tx
        .send(Command::ReprendreNode {
            run_id: p.run_id,
            node_id: p.node_id,
        })
        .await;
    StatusCode::ACCEPTED
}

// ---------------------------------------------------------------------------
// Specs des types de nœuds (pour l'IHM)
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct SpecOut {
    kind: String,
    label: &'static str,
    inputs: Vec<PortOut>,
    outputs: Vec<PortOut>,
    params: Vec<ParamOut>,
}

#[derive(Serialize)]
struct PortOut {
    name: &'static str,
    ty: String,
    group: &'static str,
}

#[derive(Serialize)]
struct ParamOut {
    name: &'static str,
    label: &'static str,
    kind: String,
    options: Vec<&'static str>,
    default: &'static str,
}

async fn specs_noeuds() -> Json<Vec<SpecOut>> {
    let v = tp_proto::model::NodeKind::ALL
        .iter()
        .map(|k| {
            let s = k.spec();
            let port = |p: &'static tp_proto::model::PortSpec| PortOut {
                name: p.name,
                ty: format!("{:?}", p.ty).to_lowercase(),
                group: p.group,
            };
            SpecOut {
                // Nom serde (`snake_case`) — cohérent avec les pipelines JSON.
                kind: serde_json::to_value(k)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_else(|| format!("{k:?}").to_lowercase()),
                label: s.label,
                inputs: s.inputs.iter().map(port).collect(),
                outputs: s.outputs.iter().map(port).collect(),
                params: s
                    .params
                    .iter()
                    .map(|p| ParamOut {
                        name: p.name,
                        label: p.label,
                        kind: format!("{:?}", p.kind)
                            .to_lowercase()
                            .split('(')
                            .next()
                            .unwrap_or("text")
                            .to_string(),
                        options: match p.kind {
                            tp_proto::model::ParamKind::Select(o) => o.to_vec(),
                            _ => vec![],
                        },
                        default: p.default,
                    })
                    .collect(),
            }
        })
        .collect();
    Json(v)
}

// ---------------------------------------------------------------------------
// WebSocket
// ---------------------------------------------------------------------------

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(s): State<AppState>,
) -> impl axum::response::IntoResponse {
    let mut rx = s.engine.subscribe();
    ws.on_upgrade(move |mut socket: WebSocket| async move {
        loop {
            tokio::select! {
                ev = rx.recv() => {
                    match ev {
                        Ok(e) => {
                            if let Ok(txt) = serde_json::to_string(&e)
                                && socket.send(Message::Text(txt.into())).await.is_err() {
                                    return;
                                }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(_) => return,
                    }
                }
                msg = socket.recv() => {
                    match msg {
                        // Commandes entrantes : entrée de terminal.
                        Some(Ok(Message::Text(t))) => {
                            if let Ok(tp_proto::events::ClientCmd::TermIn {
                                run_id,
                                node_id,
                                data,
                            }) = serde_json::from_str::<tp_proto::events::ClientCmd>(&t)
                            {
                                let _ = s.engine.tx.send(Command::TermIn {
                                    run_id,
                                    node_id,
                                    data,
                                }).await;
                            }
                        }
                        Some(Ok(Message::Close(_))) | None => return,
                        Some(Err(_)) => return,
                        _ => {}
                    }
                }
            }
        }
    })
}

/// Petite aide : sérialise une map d'états de nœuds.
#[allow(dead_code)]
fn nodes_map(v: &BTreeMap<String, tp_proto::events::NodeStatus>) -> serde_json::Value {
    serde_json::to_value(v).unwrap_or_default()
}
