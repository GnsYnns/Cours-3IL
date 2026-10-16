//! Moteur d'acteurs : Orchestrator → RunActor → NodeActor.
//!
//! Chaque acteur est une tâche tokio possédant une mailbox `mpsc` typée.
//! Les événements partent sur un `broadcast` (EventBus) consommé par les
//! clients WebSocket. Aucun état mutable partagé hors des acteurs.

use crate::build::{InputVal, build_argv, sortie_variable};
use anyhow::Context;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::{Child, Command as ProcCommand};
use tokio::sync::{Mutex, broadcast, mpsc, oneshot};
use tokio::task::JoinSet;
use tp_proto::events::{EngineEvent, NodeStatus, RunStatus, ToolEvent};
use tp_proto::model::{Node, NodeKind, Pipeline};
use tp_proto::validate::{dependances, topo_sort, validate};
use uuid::Uuid;

// ===========================================================================
// Infos publiques
// ===========================================================================

/// Info d'exécution exposée par l'API.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct RunInfo {
    pub id: String,
    pub pipeline: String,
    pub status: RunStatus,
    pub nodes: std::collections::BTreeMap<String, NodeStatus>,
    pub started: String,
    #[serde(default)]
    pub finished: Option<String>,
    #[serde(default)]
    pub erreurs: Vec<String>,
}

fn maintenant() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

// ===========================================================================
// Commandes de l'Orchestrator
// ===========================================================================

pub enum Command {
    Lancer {
        pipeline: Pipeline,
        reply: oneshot::Sender<Result<String, String>>,
    },
    Stopper {
        run_id: String,
    },
    PauseNode {
        run_id: String,
        node_id: String,
    },
    ReprendreNode {
        run_id: String,
        node_id: String,
    },
    InfoRun {
        run_id: String,
        reply: oneshot::Sender<Option<RunInfo>>,
    },
    ListeRuns {
        reply: oneshot::Sender<Vec<RunInfo>>,
    },
    /// Entrée clavier destinée au nœud `terminal` d'un run.
    TermIn {
        run_id: String,
        node_id: String,
        data: String,
    },
}

/// Commandes internes d'un run.
enum RunCmd {
    Stop,
    Pause(String),
    Reprendre(String),
    /// Données vers la session shell (via le nœud terminal `String`).
    TermIn(String, String),
}

// ===========================================================================
// Engine : point d'entrée public
// ===========================================================================

/// Handle clonable vers le moteur (mailbox de l'orchestrateur + bus).
#[derive(Clone)]
pub struct Engine {
    pub tx: mpsc::Sender<Command>,
    pub bus: broadcast::Sender<EngineEvent>,
    pub data_dir: PathBuf,
    pub tools_dir: PathBuf,
}

impl Engine {
    /// Démarre l'orchestrateur et renvoie le handle.
    pub fn demarrer(data_dir: PathBuf, tools_dir: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel(64);
        let (bus, _) = broadcast::channel(512);
        let engine = Self {
            tx,
            bus,
            data_dir,
            tools_dir,
        };
        tokio::spawn(orchestrateur(rx, engine.clone()));
        engine
    }

    /// Souscription au flux d'événements (pour les clients WS).
    pub fn subscribe(&self) -> broadcast::Receiver<EngineEvent> {
        self.bus.subscribe()
    }
}

/// État interne de l'orchestrateur.
struct RunCtl {
    ctrl: mpsc::Sender<RunCmd>,
    info: Arc<Mutex<RunInfo>>,
}

async fn orchestrateur(mut rx: mpsc::Receiver<Command>, engine: Engine) {
    let mut runs: HashMap<String, RunCtl> = HashMap::new();
    while let Some(cmd) = rx.recv().await {
        match cmd {
            Command::Lancer { pipeline, reply } => {
                let erreurs: Vec<String> =
                    validate(&pipeline).iter().map(|e| e.to_string()).collect();
                if !erreurs.is_empty() {
                    let _ = reply.send(Err(erreurs.join("; ")));
                    continue;
                }
                let run_id = Uuid::new_v4().to_string()[..8].to_string();
                let nodes = pipeline
                    .nodes
                    .iter()
                    .map(|n| (n.id.clone(), NodeStatus::Pending))
                    .collect();
                let info = Arc::new(Mutex::new(RunInfo {
                    id: run_id.clone(),
                    pipeline: pipeline.name.clone(),
                    status: RunStatus::Running,
                    nodes,
                    started: maintenant(),
                    finished: None,
                    erreurs: vec![],
                }));
                let (ctrl, ctrl_rx) = mpsc::channel(32);
                runs.insert(
                    run_id.clone(),
                    RunCtl {
                        ctrl,
                        info: info.clone(),
                    },
                );
                let bus = engine.bus.clone();
                let data = engine.data_dir.clone();
                let tools = engine.tools_dir.clone();
                let rid = run_id.clone();
                let data2 = engine.data_dir.clone();
                tokio::spawn(async move {
                    let st = run_pipeline(
                        rid.clone(),
                        pipeline,
                        bus,
                        data,
                        tools,
                        ctrl_rx,
                        info.clone(),
                    )
                    .await;
                    {
                        let mut i = info.lock().await;
                        i.status = st;
                        i.finished = Some(maintenant());
                    }
                    // Persiste le bilan du run.
                    let i = info.lock().await;
                    crate::store::Store::new(data2).sauvegarder_run(&i);
                });
                let _ = reply.send(Ok(run_id));
            }
            Command::Stopper { run_id } => {
                if let Some(r) = runs.get(&run_id) {
                    let _ = r.ctrl.send(RunCmd::Stop).await;
                }
            }
            Command::PauseNode { run_id, node_id } => {
                if let Some(r) = runs.get(&run_id) {
                    let _ = r.ctrl.send(RunCmd::Pause(node_id)).await;
                }
            }
            Command::ReprendreNode { run_id, node_id } => {
                if let Some(r) = runs.get(&run_id) {
                    let _ = r.ctrl.send(RunCmd::Reprendre(node_id)).await;
                }
            }
            Command::TermIn {
                run_id,
                node_id,
                data,
            } => {
                if let Some(r) = runs.get(&run_id) {
                    let _ = r.ctrl.send(RunCmd::TermIn(node_id, data)).await;
                }
            }
            Command::InfoRun { run_id, reply } => {
                let info = match runs.get(&run_id) {
                    Some(r) => Some(r.info.lock().await.clone()),
                    None => None,
                };
                let _ = reply.send(info);
            }
            Command::ListeRuns { reply } => {
                let mut v = Vec::new();
                for r in runs.values() {
                    v.push(r.info.lock().await.clone());
                }
                let _ = reply.send(v);
            }
        }
    }
}

// ===========================================================================
// NodeActor : exécute un nœud (sous-processus ou variable)
// ===========================================================================

/// Commandes acceptées par un NodeActor.
#[derive(Debug)]
enum NodeCmd {
    Pause,
    Reprendre,
    Stop,
}

/// Résultat de l'exécution d'un nœud.
struct NodeResult {
    status: NodeStatus,
    /// Fichier JSON de sortie (si produit).
    json: Option<PathBuf>,
    erreur: Option<String>,
}

/// Spawn un NodeActor : lance le sous-processus, relaie ses événements
/// NDJSON sur le bus, applique les commandes pause/reprise/stop.
#[allow(clippy::too_many_arguments)]
fn spawn_node(
    run_id: String,
    node: Node,
    argv: Vec<String>,
    binaire: PathBuf,
    cwd: PathBuf,
    json_out: PathBuf,
    bus: broadcast::Sender<EngineEvent>,
    ready_tx: mpsc::Sender<String>,
) -> (mpsc::Sender<NodeCmd>, tokio::task::JoinHandle<NodeResult>) {
    let (tx, mut rx) = mpsc::channel::<NodeCmd>(8);
    let handle = tokio::spawn(async move {
        let node_id = node.id.clone();
        let emit = |ev: EngineEvent| {
            let _ = bus.send(ev);
        };
        emit(EngineEvent::NodeStarted {
            run_id: run_id.clone(),
            node_id: node_id.clone(),
        });

        let spawn = |args: &[String]| -> anyhow::Result<Child> {
            let mut c = ProcCommand::new(&binaire);
            c.args(args)
                .current_dir(&cwd)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true);
            c.spawn()
                .with_context(|| format!("lancement de {}", binaire.display()))
        };

        let mut child = match spawn(&argv) {
            Ok(c) => c,
            Err(e) => {
                emit(EngineEvent::NodeEvent {
                    run_id: run_id.clone(),
                    node_id: node_id.clone(),
                    event: ToolEvent::Error {
                        msg: format!("{e:#}"),
                    },
                });
                return NodeResult {
                    status: NodeStatus::Failed,
                    json: None,
                    erreur: Some(format!("{e:#}")),
                };
            }
        };
        let pid = child.id();
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let mut stdin = child.stdin.take();

        // Lecteurs dédiés : stdout = NDJSON, stderr = logs. Ils tournent
        // jusqu'à EOF (fermeture du tube à la fin du fils) — aucun
        // événement n'est perdu quand le processus se termine.
        let bus_out = bus.clone();
        let rid_out = run_id.clone();
        let nid_out = node_id.clone();
        let lecteur_out = tokio::spawn(async move {
            let mut lignes = BufReader::new(stdout).lines();
            while let Ok(Some(l)) = lignes.next_line().await {
                if l.trim().is_empty() {
                    continue;
                }
                let event = serde_json::from_str::<ToolEvent>(&l).unwrap_or(ToolEvent::Log {
                    level: "out".into(),
                    msg: l,
                });
                if matches!(event, ToolEvent::Ready) {
                    let _ = ready_tx.send(nid_out.clone()).await;
                }
                let _ = bus_out.send(EngineEvent::NodeEvent {
                    run_id: rid_out.clone(),
                    node_id: nid_out.clone(),
                    event,
                });
            }
        });
        let bus_err = bus.clone();
        let rid_err = run_id.clone();
        let nid_err = node_id.clone();
        let lecteur_err = tokio::spawn(async move {
            let mut lignes = BufReader::new(stderr).lines();
            while let Ok(Some(l)) = lignes.next_line().await {
                let _ = bus_err.send(EngineEvent::NodeEvent {
                    run_id: rid_err.clone(),
                    node_id: nid_err.clone(),
                    event: ToolEvent::Log {
                        level: "err".into(),
                        msg: l,
                    },
                });
            }
        });

        let code: Option<i32> = loop {
            tokio::select! {
                cmd = rx.recv() => {
                    match cmd {
                        Some(NodeCmd::Pause) | Some(NodeCmd::Reprendre) => {
                            // Les outils basculent pause/reprise sur newline stdin.
                            if let Some(si) = stdin.as_mut() {
                                let _ = si.write_all(b"\n").await;
                            }
                        }
                        Some(NodeCmd::Stop) => {
                            if let Some(pid) = pid {
                                // SIGINT = arrêt propre (sauvegarde d'état).
                                unsafe { libc::kill(pid as i32, libc::SIGINT) };
                            }
                        }
                        None => {}
                    }
                }
                st = child.wait() => {
                    break st.ok().and_then(|s| s.code());
                }
            }
        };

        // Drain final : attend la fin des lecteurs (EOF garanti, les
        // tubes se ferment avec le processus).
        let _ = lecteur_out.await;
        let _ = lecteur_err.await;

        let (status, erreur) = match code {
            Some(0) => (NodeStatus::Done, None),
            Some(130) => (NodeStatus::Stopped, None),
            Some(c) => (NodeStatus::Failed, Some(format!("code de sortie {c}"))),
            None => (NodeStatus::Failed, Some("terminé sans code".into())),
        };
        let json = json_out.exists().then_some(json_out);
        NodeResult {
            status,
            json,
            erreur,
        }
    });
    (tx, handle)
}

/// Exécute un nœud `variable` en processus léger (pas de binaire).
async fn run_variable(
    run_id: &str,
    node: &Node,
    json_out: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.into(),
        node_id: node.id.clone(),
    });
    let vf = sortie_variable(node);
    let r = (|| -> anyhow::Result<()> {
        let f = std::fs::File::create(json_out)?;
        serde_json::to_writer_pretty(f, &vf)?;
        Ok(())
    })();
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id: run_id.into(),
        node_id: node.id.clone(),
        event: ToolEvent::Done {
            found: 1,
            ms: 0,
            out: None,
            json_out: Some(json_out.display().to_string()),
            interrupted: false,
        },
    });
    match r {
        Ok(()) => NodeResult {
            status: NodeStatus::Done,
            json: Some(json_out.to_path_buf()),
            erreur: None,
        },
        Err(e) => NodeResult {
            status: NodeStatus::Failed,
            json: None,
            erreur: Some(format!("{e:#}")),
        },
    }
}

/// Exécute un nœud `sortie` : fusionne les JSON des amonts connectés dans
/// un manifeste téléchargeable (processus léger, pas de binaire).
async fn run_sortie(
    run_id: &str,
    node: &Node,
    amonts: &[(String, PathBuf)],
    json_out: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.into(),
        node_id: node.id.clone(),
    });
    let mut entrees = serde_json::Map::new();
    for (src, p) in amonts {
        let v: serde_json::Value = tp_proto::lire_json(p).unwrap_or(serde_json::Value::Null);
        entrees.insert(src.clone(), v);
    }
    let doc = serde_json::json!({
        "tool": "sortie",
        "nom": node.params.get("nom").cloned().unwrap_or_else(|| "resultats".into()),
        "entrees": entrees,
    });
    let r = (|| -> anyhow::Result<()> {
        let f = std::fs::File::create(json_out)?;
        serde_json::to_writer_pretty(f, &doc)?;
        Ok(())
    })();
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id: run_id.into(),
        node_id: node.id.clone(),
        event: ToolEvent::Done {
            found: amonts.len() as u64,
            ms: 0,
            out: None,
            json_out: Some(json_out.display().to_string()),
            interrupted: false,
        },
    });
    match r {
        Ok(()) => NodeResult {
            status: NodeStatus::Done,
            json: Some(json_out.to_path_buf()),
            erreur: None,
        },
        Err(e) => NodeResult {
            status: NodeStatus::Failed,
            json: None,
            erreur: Some(format!("{e:#}")),
        },
    }
}

/// Écrit `doc` dans `json_out` et émet l'événement `Done` ; renvoie le
/// `NodeResult` correspondant (status fourni par l'appelant).
async fn fin_virtuel(
    run_id: &str,
    node: &Node,
    doc: serde_json::Value,
    json_out: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
    status: NodeStatus,
    found: u64,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.into(),
        node_id: node.id.clone(),
    });
    let r = (|| -> anyhow::Result<()> {
        let f = std::fs::File::create(json_out)?;
        serde_json::to_writer_pretty(f, &doc)?;
        Ok(())
    })();
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id: run_id.into(),
        node_id: node.id.clone(),
        event: ToolEvent::Done {
            found,
            ms: 0,
            out: None,
            json_out: Some(json_out.display().to_string()),
            interrupted: false,
        },
    });
    match r {
        Ok(()) => NodeResult {
            status,
            json: Some(json_out.to_path_buf()),
            erreur: None,
        },
        Err(e) => NodeResult {
            status: NodeStatus::Failed,
            json: None,
            erreur: Some(format!("{e:#}")),
        },
    }
}

/// Nœud `filtre` : garde les éléments du JSON amont qui passent le
/// prédicat `champ`/`op`/`valeur`.
async fn run_filtre(
    run_id: &str,
    node: &Node,
    amonts: &[(String, PathBuf)],
    json_out: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let champ = param_valeur(node, "champ").unwrap_or_default();
    let op = param_valeur(node, "op").unwrap_or_else(|| "existe".into());
    let valeur = param_valeur(node, "valeur").unwrap_or_default();
    let mut resultats = Vec::new();
    for (_, p) in amonts {
        let v: serde_json::Value = tp_proto::lire_json(p).unwrap_or(serde_json::Value::Null);
        resultats.extend(tp_proto::filtrer(&v, &champ, &op, &valeur));
    }
    let n = resultats.len() as u64;
    let doc = serde_json::json!({
        "tool": "filtre", "champ": champ, "op": op,
        "valeur": valeur, "resultats": resultats,
    });
    fin_virtuel(run_id, node, doc, json_out, bus, NodeStatus::Done, n).await
}

/// Nœud `condition` : si le prédicat passe sur les données amont,
/// manifeste passthrough + `done` ; sinon `skipped` (les descendants
/// sont ignorés en cascade).
async fn run_condition(
    run_id: &str,
    node: &Node,
    amonts: &[(String, PathBuf)],
    json_out: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let champ = param_valeur(node, "champ").unwrap_or_default();
    let op = param_valeur(node, "op").unwrap_or_else(|| "existe".into());
    let valeur = param_valeur(node, "valeur").unwrap_or_default();
    let mut entrees = serde_json::Map::new();
    let mut passe = false;
    for (src, p) in amonts {
        let v: serde_json::Value = tp_proto::lire_json(p).unwrap_or(serde_json::Value::Null);
        if tp_proto::eval_pred(tp_proto::extraire_champ(&v, &champ), &op, &valeur) {
            passe = true;
        }
        entrees.insert(src.clone(), v);
    }
    let doc = serde_json::json!({
        "tool": "condition", "passe": passe, "champ": champ,
        "op": op, "valeur": valeur, "entrees": entrees,
    });
    let status = if passe {
        NodeStatus::Done
    } else {
        NodeStatus::Skipped
    };
    fin_virtuel(run_id, node, doc, json_out, bus, status, u64::from(passe)).await
}

/// Nœud `foreach` : éclate le tableau amont en fichiers `item` (un par
/// élément, `{id}_item_{i}.json`). Renvoie le résultat + les chemins
/// des fichiers item.
async fn run_foreach(
    run_id: &str,
    node: &Node,
    amonts: &[(String, PathBuf)],
    json_out: &std::path::Path,
    run_dir: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> (NodeResult, Vec<PathBuf>) {
    let champ = param_valeur(node, "champ").unwrap_or_default();
    let max: usize = param_valeur(node, "max")
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    let mut elements = Vec::new();
    for (_, p) in amonts {
        let v: serde_json::Value = tp_proto::lire_json(p).unwrap_or(serde_json::Value::Null);
        match tp_proto::extraire_champ(&v, &champ) {
            Some(serde_json::Value::Array(a)) => elements.extend(a.iter().cloned()),
            Some(x) if !x.is_null() => elements.push(x.clone()),
            _ => {}
        }
    }
    elements.truncate(max);
    let k = elements.len();
    let mut fichiers = Vec::with_capacity(k);
    for (i, item) in elements.into_iter().enumerate() {
        // `value`/`type` = format VariableFile : un item chaîne peut
        // alimenter directement un port Text d'entrée.
        let value = match &item {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let doc = serde_json::json!({
            "tool": "foreach_item", "index": i,
            "item": item, "value": value, "type": "texte",
        });
        let f = run_dir.join(format!("{}_item_{i}.json", node.id));
        if std::fs::File::create(&f)
            .and_then(|fd| serde_json::to_writer_pretty(fd, &doc).map_err(Into::into))
            .is_ok()
        {
            fichiers.push(f);
        }
    }
    let doc = serde_json::json!({
        "tool": "foreach", "total": fichiers.len(), "champ": champ, "max": max,
    });
    (
        fin_virtuel(run_id, node, doc, json_out, bus, NodeStatus::Done, k as u64).await,
        fichiers,
    )
}

/// Nœud `collecte` : fusionne les sorties des amonts d'une région
/// `foreach` (documents `{"items": [...]}` ou valeurs simples).
async fn run_collecte(
    run_id: &str,
    node: &Node,
    amonts: &[(String, PathBuf)],
    json_out: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let mut items = Vec::new();
    for (_, p) in amonts {
        let v: serde_json::Value = tp_proto::lire_json(p).unwrap_or(serde_json::Value::Null);
        match v.get("items").and_then(|x| x.as_array()) {
            Some(a) => items.extend(a.iter().cloned()),
            None => items.push(v),
        }
    }
    let n = items.len() as u64;
    let doc = serde_json::json!({"tool": "collecte", "total": n, "items": items});
    fin_virtuel(run_id, node, doc, json_out, bus, NodeStatus::Done, n).await
}

/// Nœud `shell_rev` : session TCP vers un shell externe.
///
/// - sortie socket -> événements `TermOut` sur le bus (lus par les
///   terminaux IHM et les nœuds script_shell) ;
/// - `rx_in` <- canaux `sessions` : octets à envoyer sur la socket ;
/// - `rx_cmd` : Stop / pause / reprise.
#[allow(clippy::too_many_arguments)]
async fn session_shell(
    run_id: String,
    node_id: String,
    ip: String,
    port: u16,
    reconnexions: u32,
    mut rx_in: mpsc::Receiver<Vec<u8>>,
    mut rx_cmd: mpsc::Receiver<NodeCmd>,
    bus: broadcast::Sender<EngineEvent>,
    ready_tx: mpsc::Sender<String>,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.clone(),
        node_id: node_id.clone(),
    });
    let log = |msg: String| {
        let _ = bus.send(EngineEvent::NodeEvent {
            run_id: run_id.clone(),
            node_id: node_id.clone(),
            event: ToolEvent::Log {
                level: "info".into(),
                msg,
            },
        });
    };
    let cible = format!("{ip}:{port}");
    let mut sock = None;
    for tentative in 0..=reconnexions {
        match TcpStream::connect(&cible).await {
            Ok(s) => {
                sock = Some(s);
                break;
            }
            Err(e) => {
                log(format!(
                    "connexion à {cible} ({}/{}) : {e}",
                    tentative + 1,
                    reconnexions + 1
                ));
                if tentative < reconnexions {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        }
    }
    let Some(sock) = sock else {
        let e = format!("connexion à {cible} impossible");
        let _ = bus.send(EngineEvent::NodeEvent {
            run_id: run_id.clone(),
            node_id: node_id.clone(),
            event: ToolEvent::Error { msg: e.clone() },
        });
        return NodeResult {
            status: NodeStatus::Failed,
            json: None,
            erreur: Some(e),
        };
    };
    log(format!("session ouverte vers {cible}"));
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id: run_id.clone(),
        node_id: node_id.clone(),
        event: ToolEvent::Ready,
    });
    let _ = ready_tx.send(node_id.clone()).await;

    let (mut sr, mut sw) = sock.into_split();
    let bus_r = bus.clone();
    let rid_r = run_id.clone();
    let nid_r = node_id.clone();
    let lecteur = tokio::spawn(async move {
        let mut b = [0u8; 8192];
        loop {
            match sr.read(&mut b).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let _ = bus_r.send(EngineEvent::TermOut {
                        run_id: rid_r.clone(),
                        node_id: nid_r.clone(),
                        data: String::from_utf8_lossy(&b[..n]).into_owned(),
                    });
                }
            }
        }
    });

    loop {
        tokio::select! {
            d = rx_in.recv() => match d {
                Some(d) => {
                    if sw.write_all(&d).await.is_err() {
                        break;
                    }
                }
                None => break,
            },
            c = rx_cmd.recv() => match c {
                Some(NodeCmd::Stop) | None => break,
                _ => {}
            },
        }
    }
    lecteur.abort();
    NodeResult {
        status: NodeStatus::Done,
        json: None,
        erreur: None,
    }
}

/// Nœud `nc_listen` : écoute TCP entrante (type `nc -l`) — le shell
/// distant se connecte à la plateforme.
///
/// - bind `0.0.0.0:port`, `NodeStarted` immédiat ;
/// - `Ready` émis dès qu'une connexion entrante est acceptée ;
/// - même pont TermOut/`rx_in`/`rx_cmd` que `session_shell`.
#[allow(clippy::too_many_arguments)]
async fn session_ecoute(
    run_id: String,
    node_id: String,
    port: u16,
    mut rx_in: mpsc::Receiver<Vec<u8>>,
    mut rx_cmd: mpsc::Receiver<NodeCmd>,
    bus: broadcast::Sender<EngineEvent>,
    ready_tx: mpsc::Sender<String>,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.clone(),
        node_id: node_id.clone(),
    });
    let log = |msg: String| {
        let _ = bus.send(EngineEvent::NodeEvent {
            run_id: run_id.clone(),
            node_id: node_id.clone(),
            event: ToolEvent::Log {
                level: "info".into(),
                msg,
            },
        });
    };
    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => l,
        Err(e) => {
            let e = format!("écoute 0.0.0.0:{port} impossible : {e}");
            let _ = bus.send(EngineEvent::NodeEvent {
                run_id: run_id.clone(),
                node_id: node_id.clone(),
                event: ToolEvent::Error { msg: e.clone() },
            });
            return NodeResult {
                status: NodeStatus::Failed,
                json: None,
                erreur: Some(e),
            };
        }
    };
    log(format!(
        "écoute TCP sur 0.0.0.0:{port} — en attente de connexion"
    ));

    // Attente d'une connexion entrante, interruptible par Stop.
    let (sock, pair) = loop {
        tokio::select! {
            a = listener.accept() => match a {
                Ok((s, pair)) => break (s, pair),
                Err(e) => {
                    let msg = format!("accept : {e}");
                    return NodeResult {
                        status: NodeStatus::Failed,
                        json: None,
                        erreur: Some(msg),
                    };
                }
            },
            c = rx_cmd.recv() => match c {
                Some(NodeCmd::Stop) | None => {
                    log("écoute interrompue avant connexion".into());
                    return NodeResult {
                        status: NodeStatus::Done,
                        json: None,
                        erreur: None,
                    };
                }
                _ => {}
            },
        }
    };
    log(format!("connexion entrante depuis {pair}"));
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id: run_id.clone(),
        node_id: node_id.clone(),
        event: ToolEvent::Ready,
    });
    let _ = ready_tx.send(node_id.clone()).await;

    let (mut sr, mut sw) = sock.into_split();
    let bus_r = bus.clone();
    let rid_r = run_id.clone();
    let nid_r = node_id.clone();
    let lecteur = tokio::spawn(async move {
        let mut b = [0u8; 8192];
        loop {
            match sr.read(&mut b).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let _ = bus_r.send(EngineEvent::TermOut {
                        run_id: rid_r.clone(),
                        node_id: nid_r.clone(),
                        data: String::from_utf8_lossy(&b[..n]).into_owned(),
                    });
                }
            }
        }
    });

    loop {
        tokio::select! {
            d = rx_in.recv() => match d {
                Some(d) => {
                    if sw.write_all(&d).await.is_err() {
                        break;
                    }
                }
                None => break,
            },
            c = rx_cmd.recv() => match c {
                Some(NodeCmd::Stop) | None => break,
                _ => {}
            },
        }
    }
    lecteur.abort();
    NodeResult {
        status: NodeStatus::Done,
        json: None,
        erreur: None,
    }
}

/// Nœud `script_shell` : injecte des commandes dans la session amont et
/// collecte leurs sorties dans un artefact JSON.
#[allow(clippy::too_many_arguments)]
async fn run_script_shell(
    run_id: String,
    node_id: String,
    amont: String,
    sess: mpsc::Sender<Vec<u8>>,
    commandes: Vec<String>,
    delai: Duration,
    json_out: PathBuf,
    bus: broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.clone(),
        node_id: node_id.clone(),
    });
    let mut rx = bus.subscribe();
    let mut resultats = Vec::new();
    for cmd in &commandes {
        if sess.send(format!("{cmd}\n").into_bytes()).await.is_err() {
            break;
        }
        let mut sortie = String::new();
        let fin = Instant::now() + delai;
        loop {
            let reste = fin.saturating_duration_since(Instant::now());
            if reste.is_zero() {
                break;
            }
            match tokio::time::timeout(reste, rx.recv()).await {
                Ok(Ok(EngineEvent::TermOut {
                    node_id: s, data, ..
                })) if s == amont => sortie.push_str(&data),
                Ok(_) => continue,
                Err(_) => break,
            }
        }
        resultats.push(serde_json::json!({"commande": cmd, "sortie": sortie}));
    }
    let doc = serde_json::json!({
        "tool": "script_shell",
        "session": amont,
        "commandes": resultats,
    });
    let r = (|| -> anyhow::Result<()> {
        let f = std::fs::File::create(&json_out)?;
        serde_json::to_writer_pretty(f, &doc)?;
        Ok(())
    })();
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id,
        node_id: node_id.clone(),
        event: ToolEvent::Done {
            found: resultats.len() as u64,
            ms: 0,
            out: None,
            json_out: Some(json_out.display().to_string()),
            interrupted: false,
        },
    });
    match r {
        Ok(()) => NodeResult {
            status: NodeStatus::Done,
            json: Some(json_out),
            erreur: None,
        },
        Err(e) => NodeResult {
            status: NodeStatus::Failed,
            json: None,
            erreur: Some(format!("{e:#}")),
        },
    }
}

/// Nœud `terminal` : point d'ancrage UI, devient Done si sa session amont
/// existe (le bridging est assuré par le nœud shell_rev propriétaire).
async fn run_terminal(
    run_id: &str,
    node: &Node,
    session_ok: bool,
    bus: &broadcast::Sender<EngineEvent>,
) -> NodeResult {
    let _ = bus.send(EngineEvent::NodeStarted {
        run_id: run_id.into(),
        node_id: node.id.clone(),
    });
    let (status, ev, erreur) = if session_ok {
        (
            NodeStatus::Done,
            ToolEvent::Log {
                level: "info".into(),
                msg: "terminal attaché à la session".into(),
            },
            None,
        )
    } else {
        (
            NodeStatus::Failed,
            ToolEvent::Error {
                msg: "aucune session amont".into(),
            },
            Some("aucune session amont".to_string()),
        )
    };
    let _ = bus.send(EngineEvent::NodeEvent {
        run_id: run_id.into(),
        node_id: node.id.clone(),
        event: ev,
    });
    NodeResult {
        status,
        json: None,
        erreur,
    }
}

/// Résout une entrée `Text` connectée à un nœud variable amont.
fn entree_texte(
    pipeline: &Pipeline,
    sorties: &HashMap<String, PathBuf>,
    node: &Node,
    port: &str,
) -> Option<String> {
    let src = pipeline
        .edges
        .iter()
        .find(|e| e.to.node == node.id && e.to.port == port)?;
    let p = sorties.get(&src.from.node)?;
    tp_proto::lire_json::<tp_proto::VariableFile>(p)
        .ok()
        .map(|v| v.value)
}

/// Paramètre non vide d'un nœud.
fn param_valeur(node: &Node, nom: &str) -> Option<String> {
    node.params
        .get(nom)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Dispatch des nœuds virtuels (sans binaire) partagé entre le chemin
/// normal et les instances de région `foreach`. `Terminal` n'y figure
/// pas : il dépend de la carte `sessions`.
/// Renvoie `(NodeResult, Option<fichiers item foreach>)`.
async fn executer_virtuel(
    run_id: &str,
    node: &Node,
    amonts: &[(String, PathBuf)],
    out_json: &std::path::Path,
    run_dir: &std::path::Path,
    bus: &broadcast::Sender<EngineEvent>,
) -> Option<(NodeResult, Option<Vec<PathBuf>>)> {
    let r = match node.kind {
        NodeKind::Variable => (run_variable(run_id, node, out_json, bus).await, None),
        NodeKind::Sortie => (run_sortie(run_id, node, amonts, out_json, bus).await, None),
        NodeKind::Filtre => (run_filtre(run_id, node, amonts, out_json, bus).await, None),
        NodeKind::Condition => (
            run_condition(run_id, node, amonts, out_json, bus).await,
            None,
        ),
        NodeKind::Collecte => (
            run_collecte(run_id, node, amonts, out_json, bus).await,
            None,
        ),
        NodeKind::ForEach => {
            let (r, its) = run_foreach(run_id, node, amonts, out_json, run_dir, bus).await;
            (r, Some(its))
        }
        _ => return None,
    };
    Some(r)
}

/// Agrège les instances d'un nœud de région `foreach` quand elles sont
/// toutes terminées : fusionne leurs JSON en `{id}_all.json`
/// (`{"items":[...]}`), fixe le statut global et émet `NodeFinished`.
/// Tout skipped → Skipped ; tout failed → Failed ; sinon Done.
#[allow(clippy::too_many_arguments)]
async fn agreger_region(
    run_id: &str,
    id: &str,
    run_dir: &std::path::Path,
    sorties_items: &HashMap<String, Vec<PathBuf>>,
    statuts_items: &HashMap<String, Vec<NodeStatus>>,
    sorties: &mut HashMap<String, PathBuf>,
    termines: &mut HashMap<String, NodeStatus>,
    info: &Arc<Mutex<RunInfo>>,
    bus: &broadcast::Sender<EngineEvent>,
) {
    let sts = statuts_items.get(id).cloned().unwrap_or_default();
    let st = if sts.iter().all(|s| *s == NodeStatus::Skipped) {
        NodeStatus::Skipped
    } else if sts.iter().all(|s| *s == NodeStatus::Failed) {
        NodeStatus::Failed
    } else if sts.contains(&NodeStatus::Stopped) {
        NodeStatus::Stopped
    } else {
        NodeStatus::Done
    };
    // Fusionne les JSON d'instances (ignore les absents/illisibles).
    let mut items = Vec::new();
    if let Some(fichiers) = sorties_items.get(id) {
        for p in fichiers.iter().filter(|p| !p.as_os_str().is_empty()) {
            let v: serde_json::Value = tp_proto::lire_json(p).unwrap_or(serde_json::Value::Null);
            items.push(v);
        }
    }
    let fusion = run_dir.join(format!("{id}_all.json"));
    let doc = serde_json::json!({
        "tool": "foreach_region", "noeud": id, "items": items,
    });
    if std::fs::File::create(&fusion)
        .and_then(|f| serde_json::to_writer_pretty(f, &doc).map_err(Into::into))
        .is_ok()
    {
        sorties.insert(id.to_string(), fusion);
    }
    termines.insert(id.to_string(), st);
    info.lock().await.nodes.insert(id.to_string(), st);
    let _ = bus.send(EngineEvent::NodeFinished {
        run_id: run_id.into(),
        node_id: id.to_string(),
        status: st,
    });
}

// ===========================================================================
// RunActor : ordonnance les nœuds selon le DAG
// ===========================================================================

async fn run_pipeline(
    run_id: String,
    pipeline: Pipeline,
    bus: broadcast::Sender<EngineEvent>,
    data_dir: PathBuf,
    tools_dir: PathBuf,
    mut ctrl: mpsc::Receiver<RunCmd>,
    info: Arc<Mutex<RunInfo>>,
) -> RunStatus {
    let _ = bus.send(EngineEvent::RunStarted {
        run_id: run_id.clone(),
        pipeline: pipeline.name.clone(),
    });
    let run_dir = data_dir.join("runs").join(&run_id);
    let _ = std::fs::create_dir_all(&run_dir);

    let deps = dependances(&pipeline);
    let ordre = topo_sort(&pipeline).unwrap_or_default();
    let par_id: HashMap<&str, &Node> = pipeline.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    // node_id -> fichier .json de sortie produit
    let mut sorties: HashMap<String, PathBuf> = HashMap::new();
    let mut termines: HashMap<String, NodeStatus> = HashMap::new();
    // node_id shell_rev -> canal d'entrée de sa session TCP.
    let mut sessions: HashMap<String, mpsc::Sender<Vec<u8>>> = HashMap::new();
    // nœuds long-vivants ayant signalé Ready (service disponible).
    let mut prets: HashSet<String> = HashSet::new();
    let (ready_tx, mut ready_rx) = mpsc::channel::<String>(64);
    let mut erreurs: Vec<String> = Vec::new();

    // --- Régions foreach ---
    // nœud -> id du foreach parent (région = descendants jusqu'aux
    // frontières `collecte`, cf. tp_proto::region_foreach).
    let mut regions: HashMap<String, String> = HashMap::new();
    for n in pipeline
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::ForEach)
    {
        for d in tp_proto::region_foreach(&pipeline, &n.id) {
            regions.insert(d, n.id.clone());
        }
    }
    // foreach -> fichiers item produits ({fe}_item_{i}.json).
    let mut items: HashMap<String, Vec<PathBuf>> = HashMap::new();
    // nœud de région -> sortie/statut par index d'item.
    let mut sorties_items: HashMap<String, Vec<PathBuf>> = HashMap::new();
    let mut statuts_items: HashMap<String, Vec<NodeStatus>> = HashMap::new();
    let mut enfants: JoinSet<(String, NodeResult)> = JoinSet::new();
    let mut ctrls: HashMap<String, mpsc::Sender<NodeCmd>> = HashMap::new();
    let mut stop_demande = false;

    let set_status = |info: &Arc<Mutex<RunInfo>>, node: &str, st: NodeStatus| {
        let info = info.clone();
        let node = node.to_string();
        async move {
            info.lock().await.nodes.insert(node, st);
        }
    };

    while termines.len() < pipeline.nodes.len() {
        // --- Lancer tous les nœuds prêts ---
        for id in &ordre {
            if termines.contains_key(id) || ctrls.contains_key(id) {
                continue;
            }
            if stop_demande {
                break;
            }
            let node = (*par_id.get(id.as_str()).unwrap()).clone();

            // === Nœud de région foreach : une instance par item ===
            // (les nœuds de session restent en exécution unique : une
            // socket n'est pas duplicable par item.)
            if let Some(fe) = regions.get(id.as_str()).cloned()
                && !matches!(
                    node.kind,
                    NodeKind::ShellRev
                        | NodeKind::NcListen
                        | NodeKind::Terminal
                        | NodeKind::ScriptShell
                        | NodeKind::Victime
                )
            {
                let Some(item_files) = items.get(&fe).cloned() else {
                    continue;
                };
                let k = item_files.len();
                if k == 0 {
                    termines.insert(id.clone(), NodeStatus::Skipped);
                    set_status(&info, id, NodeStatus::Skipped).await;
                    let _ = bus.send(EngineEvent::NodeFinished {
                        run_id: run_id.clone(),
                        node_id: id.clone(),
                        status: NodeStatus::Skipped,
                    });
                    continue;
                }
                statuts_items
                    .entry(id.clone())
                    .or_insert_with(|| vec![NodeStatus::Pending; k]);
                sorties_items
                    .entry(id.clone())
                    .or_insert_with(|| vec![PathBuf::new(); k]);
                for i in 0..k {
                    if statuts_items[id.as_str()][i] != NodeStatus::Pending {
                        continue;
                    }
                    // Dépendances de l'item i : amont de même région →
                    // son instance i ; foreach → items prêts ; hors
                    // région → done/ready classique.
                    let mut pret = true;
                    let mut saut = false;
                    for e in pipeline.edges.iter().filter(|e| e.to.node == *id) {
                        if e.from.node == *fe || prets.contains(e.from.node.as_str()) {
                            continue;
                        }
                        let dep_ok = if regions.get(e.from.node.as_str()) == Some(&fe) {
                            statuts_items
                                .get(e.from.node.as_str())
                                .and_then(|v| v.get(i))
                                .copied()
                        } else {
                            termines.get(e.from.node.as_str()).copied()
                        };
                        match dep_ok {
                            Some(NodeStatus::Done) => {}
                            Some(NodeStatus::Skipped) => {
                                saut = true;
                                break;
                            }
                            _ => {
                                pret = false;
                                break;
                            }
                        }
                    }
                    if saut {
                        statuts_items.get_mut(id.as_str()).unwrap()[i] = NodeStatus::Skipped;
                        continue;
                    }
                    if !pret {
                        continue;
                    }
                    statuts_items.get_mut(id.as_str()).unwrap()[i] = NodeStatus::Running;
                    set_status(&info, id, NodeStatus::Running).await;

                    // Entrées de l'instance : foreach → item_i ; région
                    // → sortie_i ; hors région → sortie unique.
                    let mut inputs: HashMap<String, InputVal> = HashMap::new();
                    let mut amonts: Vec<(String, PathBuf)> = Vec::new();
                    for e in pipeline.edges.iter().filter(|e| e.to.node == *id) {
                        let src = if e.from.node == *fe {
                            item_files.get(i).cloned()
                        } else if regions.get(e.from.node.as_str()) == Some(&fe) {
                            sorties_items
                                .get(e.from.node.as_str())
                                .and_then(|v| v.get(i))
                                .cloned()
                                .filter(|p| !p.as_os_str().is_empty())
                        } else {
                            sorties.get(e.from.node.as_str()).cloned()
                        };
                        let Some(src) = src else { continue };
                        amonts.push((e.from.node.clone(), src.clone()));
                        let spec_in = node.kind.spec().inputs.iter().find(|p| p.name == e.to.port);
                        match spec_in.map(|p| p.ty) {
                            Some(tp_proto::model::PortType::Text) => {
                                if let Ok(vf) = tp_proto::lire_json::<tp_proto::VariableFile>(&src)
                                {
                                    inputs.insert(e.to.port.clone(), InputVal::Text(vf.value));
                                }
                            }
                            _ => {
                                inputs.insert(e.to.port.clone(), InputVal::File(src));
                            }
                        }
                    }
                    let out_txt_i = run_dir.join(format!("{id}_item{i}.txt"));
                    let out_json_i = run_dir.join(format!("{id}_item{i}.json"));
                    if let Some((r, _)) =
                        executer_virtuel(&run_id, &node, &amonts, &out_json_i, &run_dir, &bus).await
                    {
                        if let Some(j) = r.json {
                            sorties_items.get_mut(id.as_str()).unwrap()[i] = j;
                        }
                        if let Some(e2) = r.erreur {
                            erreurs.push(format!("{id}#{i}: {e2}"));
                        }
                        statuts_items.get_mut(id.as_str()).unwrap()[i] = r.status;
                        continue;
                    }
                    let binaire = {
                        let nom = node.kind.spec().binary.unwrap_or("");
                        let local = tools_dir.join(nom);
                        if local.exists() {
                            local
                        } else {
                            PathBuf::from(nom)
                        }
                    };
                    let argv = match build_argv(&node, &inputs, &out_txt_i, &out_json_i) {
                        Ok(a) => a,
                        Err(e) => {
                            erreurs.push(format!("{id}#{i}: {e:#}"));
                            statuts_items.get_mut(id.as_str()).unwrap()[i] = NodeStatus::Failed;
                            continue;
                        }
                    };
                    let (tx, h) = spawn_node(
                        run_id.clone(),
                        node.clone(),
                        argv,
                        binaire,
                        run_dir.clone(),
                        out_json_i,
                        bus.clone(),
                        ready_tx.clone(),
                    );
                    let key = format!("{id}#{i}");
                    ctrls.insert(key.clone(), tx);
                    enfants.spawn(async move {
                        (
                            key,
                            h.await.unwrap_or(NodeResult {
                                status: NodeStatus::Failed,
                                json: None,
                                erreur: Some("tâche annulée".into()),
                            }),
                        )
                    });
                }
                // Toutes instances terminées (ex. région 100 %
                // virtuelle) → agrégation immédiate.
                if statuts_items[id.as_str()]
                    .iter()
                    .all(|s| !matches!(s, NodeStatus::Pending | NodeStatus::Running))
                {
                    agreger_region(
                        &run_id,
                        id,
                        &run_dir,
                        &sorties_items,
                        &statuts_items,
                        &mut sorties,
                        &mut termines,
                        &info,
                        &bus,
                    )
                    .await;
                }
                continue;
            }

            // === Cascade skipped : un amont ignoré éteint la branche ===
            if pipeline.edges.iter().any(|e| {
                e.to.node == *id && termines.get(e.from.node.as_str()) == Some(&NodeStatus::Skipped)
            }) {
                termines.insert(id.clone(), NodeStatus::Skipped);
                set_status(&info, id, NodeStatus::Skipped).await;
                let _ = bus.send(EngineEvent::NodeFinished {
                    run_id: run_id.clone(),
                    node_id: id.clone(),
                    status: NodeStatus::Skipped,
                });
                continue;
            }

            // Un dépendant démarre quand chaque amont est terminé OU a
            // signalé Ready (nœuds à longue durée de vie : sessions shell,
            // bind shells…).
            let prets_dep = deps
                .get(id)
                .map(|d| {
                    d.iter().all(|dep| {
                        termines.get(dep) == Some(&NodeStatus::Done) || prets.contains(dep)
                    })
                })
                .unwrap_or(true);
            if !prets_dep {
                continue;
            }
            let out_txt = run_dir.join(format!("{id}.txt"));
            let out_json = run_dir.join(format!("{id}.json"));

            // --- Nœuds de session (virtuels mais longue durée de vie) ---

            // Reverse shell : ouvre la session TCP, la partage via
            // `sessions` (entrées term/script) et vis tant que la socket
            // est ouverte.
            if node.kind == NodeKind::ShellRev {
                let ip = entree_texte(&pipeline, &sorties, &node, "ip")
                    .or_else(|| param_valeur(&node, "ip"));
                let port = entree_texte(&pipeline, &sorties, &node, "port")
                    .or_else(|| param_valeur(&node, "port"))
                    .and_then(|p| p.parse::<u16>().ok());
                let recon: u32 = param_valeur(&node, "reconnexions")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(10);
                match (ip, port) {
                    (Some(ip), Some(port)) => {
                        let (tx_in, rx_in) = mpsc::channel::<Vec<u8>>(64);
                        sessions.insert(id.clone(), tx_in);
                        let (tx_cmd, rx_cmd) = mpsc::channel::<NodeCmd>(8);
                        ctrls.insert(id.clone(), tx_cmd);
                        let nid = id.clone();
                        let h = tokio::spawn(session_shell(
                            run_id.clone(),
                            nid.clone(),
                            ip,
                            port,
                            recon,
                            rx_in,
                            rx_cmd,
                            bus.clone(),
                            ready_tx.clone(),
                        ));
                        enfants.spawn(async move {
                            (
                                nid,
                                h.await.unwrap_or(NodeResult {
                                    status: NodeStatus::Failed,
                                    json: None,
                                    erreur: Some("session annulée".into()),
                                }),
                            )
                        });
                        set_status(&info, id, NodeStatus::Running).await;
                    }
                    _ => {
                        erreurs.push(format!("{id}: ip ou port manquant"));
                        termines.insert(id.clone(), NodeStatus::Failed);
                        set_status(&info, id, NodeStatus::Failed).await;
                        let _ = bus.send(EngineEvent::NodeFinished {
                            run_id: run_id.clone(),
                            node_id: id.clone(),
                            status: NodeStatus::Failed,
                        });
                    }
                }
                continue;
            }

            // Écoute TCP entrante (type nc -l) : bind + accept, la session
            // vit tant que la connexion entrante est ouverte.
            if node.kind == NodeKind::NcListen {
                let port = param_valeur(&node, "port")
                    .or_else(|| entree_texte(&pipeline, &sorties, &node, "port"))
                    .and_then(|p| p.parse::<u16>().ok());
                match port {
                    Some(port) => {
                        let (tx_in, rx_in) = mpsc::channel::<Vec<u8>>(64);
                        sessions.insert(id.clone(), tx_in);
                        let (tx_cmd, rx_cmd) = mpsc::channel::<NodeCmd>(8);
                        ctrls.insert(id.clone(), tx_cmd);
                        let nid = id.clone();
                        let h = tokio::spawn(session_ecoute(
                            run_id.clone(),
                            nid.clone(),
                            port,
                            rx_in,
                            rx_cmd,
                            bus.clone(),
                            ready_tx.clone(),
                        ));
                        enfants.spawn(async move {
                            (
                                nid,
                                h.await.unwrap_or(NodeResult {
                                    status: NodeStatus::Failed,
                                    json: None,
                                    erreur: Some("session annulée".into()),
                                }),
                            )
                        });
                        set_status(&info, id, NodeStatus::Running).await;
                    }
                    None => {
                        erreurs.push(format!("{id}: port d'écoute manquant"));
                        termines.insert(id.clone(), NodeStatus::Failed);
                        set_status(&info, id, NodeStatus::Failed).await;
                        let _ = bus.send(EngineEvent::NodeFinished {
                            run_id: run_id.clone(),
                            node_id: id.clone(),
                            status: NodeStatus::Failed,
                        });
                    }
                }
                continue;
            }

            // Script shell : injecte les commandes dans la session amont.
            if node.kind == NodeKind::ScriptShell {
                let amont = pipeline
                    .edges
                    .iter()
                    .find(|e| e.to.node == *id && e.to.port == "session")
                    .map(|e| e.from.node.clone());
                let sess = amont.as_ref().and_then(|a| sessions.get(a).cloned());
                match (amont, sess) {
                    (Some(amont), Some(sess)) => {
                        let commandes: Vec<String> = param_valeur(&node, "commandes")
                            .map(|s| s.lines().map(|l| l.to_string()).collect())
                            .unwrap_or_default();
                        let delai = param_valeur(&node, "delai_ms")
                            .and_then(|s| s.parse::<u64>().ok())
                            .map(Duration::from_millis)
                            .unwrap_or(Duration::from_millis(500));
                        let nid = id.clone();
                        let rid = run_id.clone();
                        let bus2 = bus.clone();
                        let out = out_json.clone();
                        enfants.spawn(async move {
                            (
                                nid.clone(),
                                run_script_shell(
                                    rid, nid, amont, sess, commandes, delai, out, bus2,
                                )
                                .await,
                            )
                        });
                        set_status(&info, id, NodeStatus::Running).await;
                    }
                    _ => {
                        erreurs.push(format!("{id}: aucune session amont"));
                        termines.insert(id.clone(), NodeStatus::Failed);
                        set_status(&info, id, NodeStatus::Failed).await;
                        let _ = bus.send(EngineEvent::NodeFinished {
                            run_id: run_id.clone(),
                            node_id: id.clone(),
                            status: NodeStatus::Failed,
                        });
                    }
                }
                continue;
            }

            // Nœuds virtuels (sans binaire) : résolus dans le processus
            // moteur, de façon synchrone et légère.
            let term_ok = node.kind == NodeKind::Terminal
                && pipeline.edges.iter().any(|e| {
                    e.to.node == *id
                        && e.to.port == "session"
                        && sessions.contains_key(&e.from.node)
                });
            let amonts: Vec<(String, PathBuf)> = pipeline
                .edges
                .iter()
                .filter(|e| e.to.node == *id)
                .filter_map(|e| {
                    sorties
                        .get(&e.from.node)
                        .map(|p| (e.from.node.clone(), p.clone()))
                })
                .collect();
            let r_virtuel = match node.kind {
                NodeKind::Terminal => {
                    Some((run_terminal(&run_id, &node, term_ok, &bus).await, None))
                }
                _ => executer_virtuel(&run_id, &node, &amonts, &out_json, &run_dir, &bus).await,
            };
            if let Some((r, its)) = r_virtuel {
                if let Some(its) = its {
                    items.insert(id.clone(), its);
                }
                let st = r.status;
                if let Some(j) = r.json {
                    sorties.insert(id.clone(), j);
                }
                if let Some(e) = r.erreur {
                    erreurs.push(format!("{id}: {e}"));
                }
                termines.insert(id.clone(), st);
                set_status(&info, id, st).await;
                let _ = bus.send(EngineEvent::NodeFinished {
                    run_id: run_id.clone(),
                    node_id: id.clone(),
                    status: st,
                });
                continue;
            }

            // Résolution des entrées
            let mut inputs: HashMap<String, InputVal> = HashMap::new();
            for e in pipeline.edges.iter().filter(|e| e.to.node == *id) {
                let Some(src_json) = sorties.get(&e.from.node) else {
                    continue;
                };
                let spec_in = node.kind.spec().inputs.iter().find(|p| p.name == e.to.port);
                match spec_in.map(|p| p.ty) {
                    Some(tp_proto::model::PortType::Text) => {
                        // Lit la valeur du nœud variable amont.
                        let v: anyhow::Result<tp_proto::VariableFile> =
                            tp_proto::lire_json(src_json);
                        if let Ok(vf) = v {
                            inputs.insert(e.to.port.clone(), InputVal::Text(vf.value));
                        }
                    }
                    _ => {
                        inputs.insert(e.to.port.clone(), InputVal::File(src_json.clone()));
                    }
                }
            }

            let binaire = {
                let nom = node.kind.spec().binary.unwrap_or("");
                let local = tools_dir.join(nom);
                if local.exists() {
                    local
                } else {
                    PathBuf::from(nom)
                }
            };
            let argv = match build_argv(&node, &inputs, &out_txt, &out_json) {
                Ok(a) => a,
                Err(e) => {
                    erreurs.push(format!("{id}: {e:#}"));
                    termines.insert(id.clone(), NodeStatus::Failed);
                    set_status(&info, id, NodeStatus::Failed).await;
                    let _ = bus.send(EngineEvent::NodeFinished {
                        run_id: run_id.clone(),
                        node_id: id.clone(),
                        status: NodeStatus::Failed,
                    });
                    continue;
                }
            };
            let (tx, h) = spawn_node(
                run_id.clone(),
                node,
                argv,
                binaire,
                run_dir.clone(),
                out_json,
                bus.clone(),
                ready_tx.clone(),
            );
            ctrls.insert(id.clone(), tx);
            let nid = id.clone();
            enfants.spawn(async move {
                (
                    nid,
                    h.await.unwrap_or(NodeResult {
                        status: NodeStatus::Failed,
                        json: None,
                        erreur: Some("tâche annulée".into()),
                    }),
                )
            });
            set_status(&info, id, NodeStatus::Running).await;
        }

        // --- Plus rien en cours : soit tout est terminé (ex. run 100 %
        //     virtuelle), soit les nœuds restants ont des dépendances en
        //     échec -> on les marque Failed et on sort. Sans ce garde-fou,
        //     le select! ci-dessous attendrait une commande à jamais.
        if enfants.is_empty() {
            if termines.len() >= pipeline.nodes.len() {
                break;
            }
            for id in &ordre {
                if !termines.contains_key(id) {
                    erreurs.push(format!("{id}: dépendance non satisfaite"));
                    termines.insert(id.clone(), NodeStatus::Failed);
                    set_status(&info, id, NodeStatus::Failed).await;
                    let _ = bus.send(EngineEvent::NodeFinished {
                        run_id: run_id.clone(),
                        node_id: id.clone(),
                        status: NodeStatus::Failed,
                    });
                }
            }
            break;
        }

        // --- Attendre un événement : fin de nœud ou commande ---
        tokio::select! {
            res = enfants.join_next(), if !enfants.is_empty() => {
                match res {
                    Some(Ok((id, r))) => {
                        let st = r.status;
                        ctrls.remove(&id);
                        // Clé "nid#i" = instance d'un nœud de région foreach.
                        let inst = id
                            .rsplit_once('#')
                            .and_then(|(n, s)| s.parse::<usize>().ok().map(|i| (n, i)));
                        if let Some((nid, i)) = inst {
                            if let Some(j) = r.json
                                && let Some(v) = sorties_items.get_mut(nid)
                                && i < v.len()
                            {
                                v[i] = j;
                            }
                            if let Some(e) = r.erreur {
                                erreurs.push(format!("{id}: {e}"));
                            }
                            if let Some(v) = statuts_items.get_mut(nid)
                                && i < v.len()
                            {
                                v[i] = st;
                            }
                            if statuts_items.get(nid).is_some_and(|v| {
                                v.iter().all(|s| {
                                    !matches!(s, NodeStatus::Pending | NodeStatus::Running)
                                })
                            }) {
                                agreger_region(
                                    &run_id,
                                    nid,
                                    &run_dir,
                                    &sorties_items,
                                    &statuts_items,
                                    &mut sorties,
                                    &mut termines,
                                    &info,
                                    &bus,
                                )
                                .await;
                            }
                            continue;
                        }
                        if let Some(j) = r.json { sorties.insert(id.clone(), j); }
                        if let Some(e) = r.erreur { erreurs.push(format!("{id}: {e}")); }
                        termines.insert(id.clone(), st);
                        set_status(&info, &id, st).await;
                        let _ = bus.send(EngineEvent::NodeFinished {
                            run_id: run_id.clone(), node_id: id, status: st,
                        });
                    }
                    Some(Err(e)) => {
                        erreurs.push(format!("tâche nœud en panne : {e}"));
                        // Les nœuds restants seront marqués à l'itération
                        // suivante via la garde « aucun nœud en cours ».
                    }
                    None => {}
                }
            }
            cmd = ctrl.recv() => {
                match cmd {
                    Some(RunCmd::Stop) => {
                        stop_demande = true;
                        for tx in ctrls.values() {
                            let _ = tx.send(NodeCmd::Stop).await;
                        }
                    }
                    Some(RunCmd::Pause(id)) => {
                        let prefixe = format!("{id}#");
                        let mut touche = false;
                        for (k, tx) in &ctrls {
                            if *k == id || k.starts_with(&prefixe) {
                                let _ = tx.send(NodeCmd::Pause).await;
                                touche = true;
                            }
                        }
                        if touche {
                            set_status(&info, &id, NodeStatus::Paused).await;
                        }
                    }
                    Some(RunCmd::Reprendre(id)) => {
                        let prefixe = format!("{id}#");
                        let mut touche = false;
                        for (k, tx) in &ctrls {
                            if *k == id || k.starts_with(&prefixe) {
                                let _ = tx.send(NodeCmd::Reprendre).await;
                                touche = true;
                            }
                        }
                        if touche {
                            set_status(&info, &id, NodeStatus::Running).await;
                        }
                    }
                    Some(RunCmd::TermIn(node_id, data)) => {
                        // node_id = nœud terminal ; on remonte l'arête
                        // `session` vers le shell_rev propriétaire.
                        let amont = pipeline.edges.iter()
                            .find(|e| e.to.node == node_id && e.to.port == "session")
                            .map(|e| e.from.node.clone());
                        if let Some(a) = amont
                            && let Some(tx) = sessions.get(&a)
                        {
                            let _ = tx.send(data.into_bytes()).await;
                        }
                    }
                    None => {}
                }
            }
            rd = ready_rx.recv() => {
                if let Some(id) = rd {
                    prets.insert(id);
                }
            }
        }
    }

    // --- Statut final ---
    let status = if stop_demande || termines.values().any(|s| *s == NodeStatus::Stopped) {
        RunStatus::Stopped
    } else if termines.values().any(|s| *s == NodeStatus::Failed) {
        RunStatus::Failed
    } else {
        RunStatus::Done
    };
    {
        let mut i = info.lock().await;
        i.erreurs = erreurs;
    }
    let _ = bus.send(EngineEvent::RunFinished { run_id, status });
    status
}
