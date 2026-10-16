//! engine : moteur d'exécution de pipelines — acteurs Tokio + API axum.

pub mod actors;
pub mod api;
pub mod build;
pub mod store;

pub use actors::{Command, Engine, RunInfo};

#[cfg(test)]
mod tests {
    use super::*;
    use build::InputVal;
    use std::collections::HashMap;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use tp_proto::events::*;
    use tp_proto::model::*;

    fn node(id: &str, kind: NodeKind, params: &[(&str, &str)]) -> Node {
        Node {
            id: id.into(),
            kind,
            x: 0.0,
            y: 0.0,
            params: params
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    // ---- build_argv ----

    #[test]
    fn argv_ping_sweep_variable() {
        let n = node("s", NodeKind::PingSweep, &[("vitesse", "rapide")]);
        let mut inputs = HashMap::new();
        inputs.insert("cible".into(), InputVal::Text("10.0.0.0/24".into()));
        let argv = build::build_argv(
            &n,
            &inputs,
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--subnet".to_string()));
        assert!(argv.contains(&"10.0.0.0/24".to_string()));
        assert!(argv.contains(&"--vitesse".to_string()));
        assert!(argv.contains(&"--events".to_string()));
        // IP seule -> --ip
        inputs.insert("cible".into(), InputVal::Text("10.0.0.1".into()));
        let argv = build::build_argv(
            &n,
            &inputs,
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--ip".to_string()));
    }

    #[test]
    fn argv_port_scan_hotes_json() {
        let n = node("p", NodeKind::PortScan, &[("ports", "web")]);
        let mut inputs = HashMap::new();
        inputs.insert("hotes".into(), InputVal::File(PathBuf::from("sweep.json")));
        let argv = build::build_argv(
            &n,
            &inputs,
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        let pos = argv.iter().position(|a| a == "--hotes-json").unwrap();
        assert_eq!(argv[pos + 1], "sweep.json");
        assert!(argv.contains(&"web".to_string()));
    }

    #[test]
    fn argv_fuzzing_cibles_et_url() {
        let n = node(
            "f",
            NodeKind::FuzzingHttp,
            &[("wordlist", "w.txt"), ("extensions", "php")],
        );
        let mut inputs = HashMap::new();
        inputs.insert("cibles".into(), InputVal::File(PathBuf::from("ports.json")));
        let argv = build::build_argv(
            &n,
            &inputs,
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--cibles-json".to_string()));
        assert!(argv.contains(&"-w".to_string()));
        assert!(argv.contains(&"php".to_string()));
        // Variante : URL en paramètre sans entrée connectée.
        let n2 = node("f", NodeKind::FuzzingHttp, &[("url", "http://x/")]);
        let argv = build::build_argv(
            &n2,
            &HashMap::new(),
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--url".to_string()));
    }

    // ---- Pipeline complète via l'Engine (faux binaire shell) ----

    /// Crée un faux outil : script shell émettant du NDJSON et écrivant
    /// le fichier --json demandé.
    fn faux_outil(dir: &std::path::Path, nom: &str, script: &str) -> PathBuf {
        let f = dir.join(nom);
        let mut fd = std::fs::File::create(&f).unwrap();
        writeln!(fd, "#!/bin/sh\n{script}").unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        f
    }

    #[tokio::test]
    async fn run_pipeline_avec_faux_outils() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();

        // Faux ping_sweep : émet start + hit + done, écrit un SweepFile.
        faux_outil(
            tools.path(),
            "ping_sweep",
            r#"
JSON=""
while [ $# -gt 0 ]; do
  [ "$1" = "--json" ] && { JSON="$2"; shift 2; continue; }
  shift
done
echo '{"ev":"start","tool":"ping_sweep","total":1,"desc":"fake"}'
echo '{"ev":"hit","data":{"ip":"10.9.9.9"}}'
echo "{\"tool\":\"ping_sweep\",\"date\":\"x\",\"hotes\":[{\"ip\":\"10.9.9.9\",\"nom\":\"\",\"latence_ms\":1,\"ttl\":64,\"os\":\"x\"}]}" > "$JSON"
echo '{"ev":"done","found":1,"ms":1,"interrupted":false}'
"#,
        );
        // Faux port_scan : vérifie qu'il reçoit --hotes-json.
        faux_outil(
            tools.path(),
            "port_scan",
            r#"
JSON=""; HOTES=""
while [ $# -gt 0 ]; do
  case "$1" in
    --json) JSON="$2"; shift 2 ;;
    --hotes-json) HOTES="$2"; shift 2 ;;
    *) shift ;;
  esac
done
[ -f "$HOTES" ] || { echo '{"ev":"error","msg":"hotes-json manquant"}'; exit 3; }
echo '{"ev":"start","tool":"port_scan","total":1,"desc":"fake"}'
echo "{\"tool\":\"port_scan\",\"date\":\"x\",\"ports\":[{\"ip\":\"10.9.9.9\",\"port\":80,\"service\":\"http\",\"latence_ms\":1,\"banniere\":\"\",\"nom\":\"\"}]}" > "$JSON"
echo '{"ev":"done","found":1,"ms":1,"interrupted":false}'
"#,
        );

        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let mut rx = engine.subscribe();

        let p = Pipeline {
            name: "fake".into(),
            nodes: vec![
                node("cidr", NodeKind::Variable, &[("value", "10.0.0.0/24")]),
                node("sweep", NodeKind::PingSweep, &[]),
                node("scan", NodeKind::PortScan, &[]),
            ],
            edges: vec![
                Edge {
                    from: PortRef {
                        node: "cidr".into(),
                        port: "value".into(),
                    },
                    to: PortRef {
                        node: "sweep".into(),
                        port: "cible".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "sweep".into(),
                        port: "hotes".into(),
                    },
                    to: PortRef {
                        node: "scan".into(),
                        port: "hotes".into(),
                    },
                },
            ],
        };

        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();
        assert_eq!(run_id.len(), 8);

        // Attend RunFinished::Done sur le bus.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut vus = Vec::new();
        loop {
            assert!(std::time::Instant::now() < deadline, "timeout run");
            let ev = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
                .await
                .expect("pas d'événement")
                .unwrap();
            vus.push(ev.clone());
            if let EngineEvent::RunFinished { status, .. } = ev {
                assert_eq!(status, RunStatus::Done);
                break;
            }
        }
        // Le sweep a émis un hit et le scan a trouvé --hotes-json.
        if !vus.iter().any(|e| {
            matches!(e,
            EngineEvent::NodeEvent { node_id, event: ToolEvent::Hit { .. }, .. }
            if node_id == "sweep")
        }) {
            panic!("pas de hit sweep ; événements reçus : {vus:#?}");
        }
        // Fichiers produits.
        assert!(
            data.path()
                .join("runs")
                .join(&run_id)
                .join("sweep.json")
                .exists()
        );
        assert!(
            data.path()
                .join("runs")
                .join(&run_id)
                .join("scan.json")
                .exists()
        );
        assert!(
            data.path()
                .join("runs")
                .join(&run_id)
                .join("cidr.json")
                .exists()
        );
        // run.json persisté.
        let f = data.path().join("runs").join(&run_id).join("run.json");
        assert!(f.exists());
        let info: RunInfo = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(info.status, RunStatus::Done);
        assert_eq!(info.nodes.get("scan"), Some(&NodeStatus::Done));
    }

    /// variable -> sortie : pipeline 100 % virtuelle, le manifeste
    /// fusionne le JSON de l'amont.
    #[tokio::test]
    async fn run_sortie_produit_manifeste() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let mut rx = engine.subscribe();

        let p = Pipeline {
            name: "virtuelle".into(),
            nodes: vec![
                node(
                    "cidr",
                    NodeKind::Variable,
                    &[("value", "10.0.0.0/24"), ("type", "cidr")],
                ),
                node("out", NodeKind::Sortie, &[("nom", "export")]),
            ],
            edges: vec![Edge {
                from: PortRef {
                    node: "cidr".into(),
                    port: "value".into(),
                },
                to: PortRef {
                    node: "out".into(),
                    port: "resultats".into(),
                },
            }],
        };
        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            assert!(std::time::Instant::now() < deadline, "timeout run");
            let ev = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
                .await
                .expect("pas d'événement")
                .unwrap();
            if let EngineEvent::RunFinished { status, .. } = ev {
                assert_eq!(status, RunStatus::Done);
                break;
            }
        }

        let f = data.path().join("runs").join(&run_id).join("out.json");
        let doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(doc["tool"], "sortie");
        assert_eq!(doc["nom"], "export");
        assert_eq!(doc["entrees"]["cidr"]["value"], "10.0.0.0/24");
        assert_eq!(doc["entrees"]["cidr"]["type"], "cidr");
    }

    /// Intégration shell : un listener TCP joue le rôle du shell distant
    /// (il ré-émet chaque octet reçu précédé de `>`). Valide :
    /// - `shell_rev` établit la session et débloque ses dépendants (Ready)
    ///   tout en restant Running ;
    /// - `script_shell` injecte ses commandes automatiquement ;
    /// - `TermIn` (nœud terminal) est routé vers la socket et produit
    ///   `TermOut` sur le bus.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn pipeline_shell_rev_terminal_script() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        // --- Faux shell distant : echo préfixé ---
        let lis = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = lis.local_addr().unwrap().port();
        tokio::spawn(async move {
            let Ok((mut sock, _)) = lis.accept().await else {
                return;
            };
            let mut buf = [0u8; 2048];
            loop {
                match sock.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let mut rep = b">".to_vec();
                        rep.extend_from_slice(&buf[..n]);
                        if sock.write_all(&rep).await.is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let mut rx = engine.subscribe();

        let p = Pipeline {
            name: "shell-lab".into(),
            nodes: vec![
                node(
                    "vip",
                    NodeKind::Variable,
                    &[("value", "127.0.0.1"), ("type", "ip")],
                ),
                node(
                    "vpt",
                    NodeKind::Variable,
                    &[("value", &port.to_string()), ("type", "port")],
                ),
                node("sh", NodeKind::ShellRev, &[("reconnexions", "5")]),
                node("t1", NodeKind::Terminal, &[]),
                node(
                    "sc",
                    NodeKind::ScriptShell,
                    &[("commandes", "echo COUCOU"), ("delai_ms", "300")],
                ),
            ],
            edges: vec![
                Edge {
                    from: PortRef {
                        node: "vip".into(),
                        port: "value".into(),
                    },
                    to: PortRef {
                        node: "sh".into(),
                        port: "ip".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "vpt".into(),
                        port: "value".into(),
                    },
                    to: PortRef {
                        node: "sh".into(),
                        port: "port".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "sh".into(),
                        port: "terminal".into(),
                    },
                    to: PortRef {
                        node: "t1".into(),
                        port: "session".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "sh".into(),
                        port: "script".into(),
                    },
                    to: PortRef {
                        node: "sc".into(),
                        port: "session".into(),
                    },
                },
            ],
        };

        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let mut termouts: Vec<String> = Vec::new();
        let mut t1_done = false;
        let mut sc_done = false;
        let mut run_finie = false;
        while std::time::Instant::now() < deadline && !run_finie {
            let ev = tokio::time::timeout(std::time::Duration::from_secs(10), rx.recv())
                .await
                .expect("pas d'événement")
                .unwrap();
            match ev {
                EngineEvent::TermOut {
                    node_id, data: d, ..
                } => {
                    assert_eq!(node_id, "sh");
                    termouts.push(d);
                }
                EngineEvent::NodeFinished {
                    node_id, status, ..
                } => {
                    if node_id == "t1" {
                        assert_eq!(status, NodeStatus::Done);
                        t1_done = true;
                    }
                    if node_id == "sc" && status == NodeStatus::Done {
                        sc_done = true;
                        // Script terminé → test de l'entrée interactive.
                        engine
                            .tx
                            .send(Command::TermIn {
                                run_id: run_id.clone(),
                                node_id: "t1".into(),
                                data: "whoami\n".into(),
                            })
                            .await
                            .unwrap();
                    }
                }
                EngineEvent::RunFinished { .. } => run_finie = true,
                _ => {}
            }
            if sc_done && termouts.iter().any(|d| d.contains("whoami")) {
                engine
                    .tx
                    .send(Command::Stopper {
                        run_id: run_id.clone(),
                    })
                    .await
                    .unwrap();
            }
        }
        assert!(run_finie, "run jamais terminée");
        assert!(t1_done, "terminal non attaché");
        assert!(sc_done, "script_shell non terminé");
        let tout = termouts.concat();
        assert!(tout.contains("COUCOU"), "sortie script absente : {tout:?}");
        assert!(tout.contains("whoami"), "TermIn non routé : {tout:?}");

        // Artefact du script shell.
        let f = data.path().join("runs").join(&run_id).join("sc.json");
        let doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(doc["tool"], "script_shell");
        assert_eq!(doc["commandes"][0]["commande"], "echo COUCOU");
    }

    /// `nc_listen` : le moteur écoute, un client TCP entrant déclenche
    /// Ready ; les octets reçus deviennent des `TermOut`, `TermIn` est
    /// renvoyé au client ; Stop ferme la session proprement.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn pipeline_nc_listen_session() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let mut rx = engine.subscribe();

        // Port libre (petit risque de course, acceptable en test local).
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();

        let p = Pipeline {
            name: "nc-lab".into(),
            nodes: vec![
                node("nc", NodeKind::NcListen, &[("port", &port.to_string())]),
                node("t1", NodeKind::Terminal, &[]),
            ],
            edges: vec![Edge {
                from: PortRef {
                    node: "nc".into(),
                    port: "terminal".into(),
                },
                to: PortRef {
                    node: "t1".into(),
                    port: "session".into(),
                },
            }],
        };

        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();

        // Attendre le bind (NodeStarted) puis se connecter.
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let mut client = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connexion au listener");

        // Le client envoie -> doit produire un TermOut côté bus.
        client.write_all(b"COUCOU\n").await.unwrap();

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let mut termouts: Vec<String> = Vec::new();
        let mut t1_done = false;
        let mut ready = false;
        while std::time::Instant::now() < deadline {
            let Ok(Ok(ev)) =
                tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv()).await
            else {
                break;
            };
            match ev {
                EngineEvent::TermOut { node_id, data, .. } => {
                    assert_eq!(node_id, "nc");
                    termouts.push(data);
                }
                EngineEvent::NodeEvent {
                    node_id,
                    event: ToolEvent::Ready,
                    ..
                } => {
                    assert_eq!(node_id, "nc");
                    ready = true;
                }
                EngineEvent::NodeFinished {
                    node_id, status, ..
                } if node_id == "t1" => {
                    t1_done = status == NodeStatus::Done;
                }
                _ => {}
            }
            if ready && termouts.iter().any(|d| d.contains("COUCOU")) && t1_done {
                break;
            }
        }
        assert!(ready, "Ready jamais émis");
        assert!(t1_done, "terminal non attaché");
        assert!(
            termouts.concat().contains("COUCOU"),
            "TermOut absent : {termouts:?}"
        );

        // TermIn -> le client reçoit les octets.
        engine
            .tx
            .send(Command::TermIn {
                run_id: run_id.clone(),
                node_id: "t1".into(),
                data: "ping\n".into(),
            })
            .await
            .unwrap();
        let mut buf = [0u8; 64];
        let n = tokio::time::timeout(std::time::Duration::from_secs(5), client.read(&mut buf))
            .await
            .expect("pas de réponse")
            .expect("lecture client");
        assert_eq!(&buf[..n], b"ping\n");

        engine
            .tx
            .send(Command::Stopper {
                run_id: run_id.clone(),
            })
            .await
            .unwrap();
    }

    /// WebSocket bout en bout : un client envoie `term_in` sur /ws et reçoit
    /// la sortie du shell en `term_out` sur le même socket.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ws_term_in_term_out() {
        use futures_util::{SinkExt, StreamExt};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        // Faux shell distant : echo préfixé.
        let lis = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let sh_port = lis.local_addr().unwrap().port();
        tokio::spawn(async move {
            let Ok((mut sock, _)) = lis.accept().await else {
                return;
            };
            let mut buf = [0u8; 2048];
            loop {
                match sock.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let mut rep = b"remote:".to_vec();
                        rep.extend_from_slice(&buf[..n]);
                        if sock.write_all(&rep).await.is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let app = api::router(engine.clone(), data.path().join("wl"));
        let lis_http = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let http_port = lis_http.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(lis_http, app).await.unwrap() });

        let p = Pipeline {
            name: "ws".into(),
            nodes: vec![
                node(
                    "sh",
                    NodeKind::ShellRev,
                    &[("ip", "127.0.0.1"), ("port", &sh_port.to_string())],
                ),
                node("t1", NodeKind::Terminal, &[]),
            ],
            edges: vec![Edge {
                from: PortRef {
                    node: "sh".into(),
                    port: "terminal".into(),
                },
                to: PortRef {
                    node: "t1".into(),
                    port: "session".into(),
                },
            }],
        };
        // Client WebSocket connecté AVANT le lancement : le handler ne
        // s'abonne au bus qu'à l'upgrade, sans quoi les premiers événements
        // (RunStarted, Ready…) seraient perdus.
        let url = format!("ws://127.0.0.1:{http_port}/ws");
        let (mut ws, _) = tokio_tungstenite::connect_async(&url).await.unwrap();

        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();

        // Attendre la Ready de sh (événement node_event ready) puis envoyer
        // term_in pour le nœud terminal t1.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let mut envoye = false;
        loop {
            assert!(std::time::Instant::now() < deadline, "timeout ws");
            let msg = tokio::time::timeout(std::time::Duration::from_secs(8), ws.next())
                .await
                .expect("pas de message ws")
                .expect("ws fermé")
                .unwrap();
            let tokio_tungstenite::tungstenite::Message::Text(t) = msg else {
                continue;
            };
            let Ok(ev) = serde_json::from_str::<EngineEvent>(&t) else {
                continue;
            };
            match &ev {
                EngineEvent::NodeEvent {
                    node_id,
                    event: ToolEvent::Ready,
                    ..
                } if node_id == "sh" && !envoye => {
                    envoye = true;
                    let cmd = serde_json::to_string(&ClientCmd::TermIn {
                        run_id: run_id.clone(),
                        node_id: "t1".into(),
                        data: "echo VIA_WS\n".into(),
                    })
                    .unwrap();
                    ws.send(tokio_tungstenite::tungstenite::Message::Text(cmd.into()))
                        .await
                        .unwrap();
                }
                EngineEvent::TermOut { node_id, data, .. }
                    if node_id == "sh" && data.contains("VIA_WS") =>
                {
                    break;
                }
                _ => {}
            }
        }
        // Sortie de boucle = term_out reçu (sinon le timeout a paniqué).
    }

    #[tokio::test]
    async fn pipeline_invalide_refusee() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        // Sweep sans source -> EntreeManquante.
        let p = Pipeline {
            name: "bad".into(),
            nodes: vec![node("sweep", NodeKind::PingSweep, &[])],
            edges: vec![],
        };
        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        assert!(rep.await.unwrap().is_err());
    }

    // ---- API ----

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn api_specs_et_pipelines() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let app = api::router(engine, data.path().join("wl"));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let base = format!("http://127.0.0.1:{port}");

        // Les appels ureq (bloquants) passent par spawn_blocking.
        let b = base.clone();
        let specs: serde_json::Value = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/specs"))
                .call()
                .unwrap()
                .into_body()
                .read_json()
                .unwrap()
        })
        .await
        .unwrap();
        assert!(specs.as_array().unwrap().len() >= 4);

        // POST /api/pipelines avec une pipeline valide
        let p = Pipeline {
            name: "sauvee".into(),
            nodes: vec![node("cidr", NodeKind::Variable, &[("value", "x")])],
            edges: vec![],
        };
        let b = base.clone();
        let code = tokio::task::spawn_blocking(move || {
            ureq::post(format!("{b}/api/pipelines"))
                .send_json(&p)
                .unwrap()
                .status()
                .as_u16()
        })
        .await
        .unwrap();
        assert_eq!(code, 200);

        let b = base.clone();
        let noms: Vec<String> = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/pipelines"))
                .call()
                .unwrap()
                .into_body()
                .read_json()
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(noms, vec!["sauvee"]);

        let b = base.clone();
        let relu: Pipeline = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/pipelines/sauvee"))
                .call()
                .unwrap()
                .into_body()
                .read_json()
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(relu.name, "sauvee");

        // Pipeline invalide -> 400
        let bad = Pipeline {
            name: "bad".into(),
            nodes: vec![node("sweep", NodeKind::PingSweep, &[])],
            edges: vec![],
        };
        let b = base.clone();
        let err = tokio::task::spawn_blocking(move || {
            ureq::post(format!("{b}/api/pipelines"))
                .send_json(&bad)
                .is_err()
        })
        .await
        .unwrap();
        assert!(err);
    }

    /// CRUD /api/wordlists : PUT crée, GET liste/lit, DELETE supprime ;
    /// noms dangereux refusés.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn api_wordlists_crud() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let wl = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let app = api::router(engine, wl.path().to_path_buf());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let base = format!("http://127.0.0.1:{port}");

        // PUT (upload) + GET contenu.
        let b = base.clone();
        let code = tokio::task::spawn_blocking(move || {
            ureq::put(format!("{b}/api/wordlists/test.txt"))
                .send("alpha\nbeta\n")
                .unwrap()
                .status()
                .as_u16()
        })
        .await
        .unwrap();
        assert_eq!(code, 200);
        assert!(wl.path().join("test.txt").exists());

        let b = base.clone();
        let corps = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/wordlists/test.txt"))
                .call()
                .unwrap()
                .into_body()
                .read_to_string()
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(corps, "alpha\nbeta\n");

        // GET liste : [{nom, taille}].
        let b = base.clone();
        let liste: serde_json::Value = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/wordlists"))
                .call()
                .unwrap()
                .into_body()
                .read_json()
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(liste[0]["nom"], "test.txt");
        assert_eq!(liste[0]["taille"], 11);

        // Inconnu -> 404.
        let b = base.clone();
        let code_404 = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/wordlists/absent.txt"))
                .call()
                .is_err()
        })
        .await
        .unwrap();
        assert!(code_404);

        // DELETE puis 404.
        let b = base.clone();
        let (del, apres) = tokio::task::spawn_blocking(move || {
            let d = ureq::delete(format!("{b}/api/wordlists/test.txt"))
                .call()
                .unwrap()
                .status()
                .as_u16();
            let a = ureq::get(format!("{b}/api/wordlists/test.txt"))
                .call()
                .is_err();
            (d, a)
        })
        .await
        .unwrap();
        assert_eq!(del, 204);
        assert!(apres);

        // Sanitizer de noms : tests unitaires directs.
        assert!(api::nom_wordlist_ok("mots.txt"));
        assert!(api::nom_wordlist_ok("ma-liste_2.txt"));
        assert!(!api::nom_wordlist_ok(".."));
        assert!(!api::nom_wordlist_ok("../x"));
        assert!(!api::nom_wordlist_ok("a/b"));
        assert!(!api::nom_wordlist_ok(".cache"));
        assert!(!api::nom_wordlist_ok(""));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn api_fichier_run_telechargeable() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let app = api::router(engine, data.path().join("wl"));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let base = format!("http://127.0.0.1:{port}");

        // Simule un artefact de run.
        let d = data.path().join("runs").join("r1");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("out.json"), r#"{"tool":"sortie"}"#).unwrap();

        let b = base.clone();
        let (code, corps, cd) = tokio::task::spawn_blocking(move || {
            let r = ureq::get(format!("{b}/api/runs/r1/files/out?ext=json"))
                .call()
                .unwrap();
            let code = r.status().as_u16();
            let cd = r
                .headers()
                .get("content-disposition")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let corps = r.into_body().read_to_string().unwrap();
            (code, corps, cd)
        })
        .await
        .unwrap();
        assert_eq!(code, 200);
        assert_eq!(corps, r#"{"tool":"sortie"}"#);
        assert!(cd.contains("attachment"));
        assert!(cd.contains("r1-out.json"));

        // Nœud ou run absent -> 404 ; ext interdite -> 404.
        let b = base.clone();
        let code = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{b}/api/runs/r1/files/absent"))
                .call()
                .map(|r| r.status().as_u16())
                .unwrap_or(404)
        })
        .await
        .unwrap();
        assert_eq!(code, 404);
        let code = tokio::task::spawn_blocking(move || {
            ureq::get(format!("{base}/api/runs/r1/files/out?ext=exe"))
                .call()
                .map(|r| r.status().as_u16())
                .unwrap_or(404)
        })
        .await
        .unwrap();
        assert_eq!(code, 404);
    }

    // ---- argv des nouveaux outils ----

    #[test]
    fn argv_nouveaux_outils() {
        let hc = node(
            "hc",
            NodeKind::HashCrack,
            &[("algo", "sha256"), ("wordlist", "w.txt")],
        );
        let mut inputs = HashMap::new();
        inputs.insert("hashes".into(), InputVal::Text("abc123".into()));
        let argv = build::build_argv(
            &hc,
            &inputs,
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--hash".to_string()));
        assert!(argv.contains(&"abc123".to_string()));
        assert!(argv.contains(&"sha256".to_string()));
        assert!(argv.contains(&"-w".to_string()));

        let de = node(
            "de",
            NodeKind::DnsEnum,
            &[("domaine", "x.tld"), ("wordlist", "w.txt")],
        );
        let argv = build::build_argv(
            &de,
            &HashMap::new(),
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--domaine".to_string()));
        assert!(argv.contains(&"x.tld".to_string()));

        let bf = node(
            "bf",
            NodeKind::BruteForce,
            &[
                ("cible", "10.0.0.1"),
                ("service", "http-basic"),
                ("users", "u.txt"),
                ("passwords", "p.txt"),
            ],
        );
        let argv = build::build_argv(
            &bf,
            &HashMap::new(),
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--cible".to_string()));
        assert!(argv.contains(&"http-basic".to_string()));
        assert!(argv.contains(&"-U".to_string()));
        assert!(argv.contains(&"-P".to_string()));

        // Port `mots` connecté -> --mots-json prime sur -P/-w.
        let mut inputs = HashMap::new();
        inputs.insert("mots".into(), InputVal::File(PathBuf::from("wl.json")));
        let argv = build::build_argv(
            &bf,
            &inputs,
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--mots-json".to_string()));
        assert!(!argv.contains(&"-P".to_string()));

        // wordlist_web : entrée + url, flags.
        let ww = node(
            "ww",
            NodeKind::WordlistWeb,
            &[
                ("url", "http://a/"),
                ("profondeur", "1"),
                ("min_len", "4"),
                ("emails", "true"),
                ("max", "200"),
            ],
        );
        let argv = build::build_argv(
            &ww,
            &HashMap::new(),
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--url".to_string()));
        assert!(argv.contains(&"--min-len".to_string()));
        assert!(argv.contains(&"--emails".to_string()));
        // Sans source -> erreur.
        let ww_vide = node("ww2", NodeKind::WordlistWeb, &[]);
        assert!(
            build::build_argv(
                &ww_vide,
                &HashMap::new(),
                &PathBuf::from("o.txt"),
                &PathBuf::from("o.json")
            )
            .is_err()
        );

        // wordlist_profil : mots + leet + plage.
        let wp = node(
            "wp",
            NodeKind::WordlistProfil,
            &[
                ("mots", "admin,root"),
                ("dates", "12041990"),
                ("leet", "true"),
                ("annees", "1980-2030"),
                ("nums", "99"),
                ("max", "20000"),
            ],
        );
        let argv = build::build_argv(
            &wp,
            &HashMap::new(),
            &PathBuf::from("o.txt"),
            &PathBuf::from("o.json"),
        )
        .unwrap();
        assert!(argv.contains(&"--mots".to_string()));
        assert!(argv.contains(&"admin,root".to_string()));
        assert!(argv.contains(&"--leet".to_string()));
        // Sans mots ni entrée -> erreur.
        let wp_vide = node("wp2", NodeKind::WordlistProfil, &[]);
        assert!(
            build::build_argv(
                &wp_vide,
                &HashMap::new(),
                &PathBuf::from("o.txt"),
                &PathBuf::from("o.json")
            )
            .is_err()
        );

        // Nœud virtuel -> erreur.
        let f = node("f", NodeKind::Filtre, &[]);
        assert!(
            build::build_argv(
                &f,
                &HashMap::new(),
                &PathBuf::from("o.txt"),
                &PathBuf::from("o.json")
            )
            .is_err()
        );
    }

    /// foreach : sweep (3 hôtes) -> condition vraie -> foreach -> filtre
    /// (1 instance par item) -> collecte -> sortie.
    #[tokio::test]
    async fn pipeline_foreach_filtre_collecte() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();

        faux_outil(
            tools.path(),
            "ping_sweep",
            r#"
JSON=""
while [ $# -gt 0 ]; do
  [ "$1" = "--json" ] && { JSON="$2"; shift 2; continue; }
  shift
done
echo '{"ev":"start","tool":"ping_sweep","total":1,"desc":"fake"}'
echo '{"tool":"ping_sweep","date":"x","hotes":[{"ip":"10.0.0.1","nom":"","latence_ms":1,"ttl":64,"os":""},{"ip":"10.0.0.2","nom":"","latence_ms":1,"ttl":64,"os":""},{"ip":"10.0.0.3","nom":"","latence_ms":1,"ttl":64,"os":""}]}' > "$JSON"
echo '{"ev":"done","found":3,"ms":1,"interrupted":false}'
"#,
        );

        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let mut rx = engine.subscribe();
        let p = Pipeline {
            name: "boucle".into(),
            nodes: vec![
                node("sweep", NodeKind::PingSweep, &[("cible", "10.0.0.0/24")]),
                node(
                    "c",
                    NodeKind::Condition,
                    &[("champ", "hotes"), ("op", "superieur"), ("valeur", "0")],
                ),
                node("fe", NodeKind::ForEach, &[("champ", "entrees.sweep.hotes")]),
                node(
                    "fil",
                    NodeKind::Filtre,
                    &[("champ", "item.ip"), ("op", "existe")],
                ),
                node("col", NodeKind::Collecte, &[]),
                node("out", NodeKind::Sortie, &[]),
            ],
            edges: vec![
                Edge {
                    from: PortRef {
                        node: "sweep".into(),
                        port: "hotes".into(),
                    },
                    to: PortRef {
                        node: "c".into(),
                        port: "donnees".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "c".into(),
                        port: "passe".into(),
                    },
                    to: PortRef {
                        node: "fe".into(),
                        port: "liste".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "fe".into(),
                        port: "item".into(),
                    },
                    to: PortRef {
                        node: "fil".into(),
                        port: "donnees".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "fil".into(),
                        port: "resultats".into(),
                    },
                    to: PortRef {
                        node: "col".into(),
                        port: "resultats".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "col".into(),
                        port: "resultats".into(),
                    },
                    to: PortRef {
                        node: "out".into(),
                        port: "resultats".into(),
                    },
                },
            ],
        };

        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            assert!(std::time::Instant::now() < deadline, "timeout run");
            let ev = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
                .await
                .expect("pas d'événement")
                .unwrap();
            if let EngineEvent::RunFinished { status, .. } = ev {
                assert_eq!(status, RunStatus::Done);
                break;
            }
        }

        let dir = data.path().join("runs").join(&run_id);
        // 3 items -> 3 instances de filtre + fichier fusionné.
        for i in 0..3 {
            assert!(
                dir.join(format!("fe_item_{i}.json")).exists(),
                "item fe {i}"
            );
            assert!(
                dir.join(format!("fil_item{i}.json")).exists(),
                "item fil {i}"
            );
        }
        assert!(dir.join("fil_all.json").exists());
        // collecte : 3 docs filtre fusionnés.
        let col: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("col.json")).unwrap()).unwrap();
        assert_eq!(col["total"], 3);
        assert_eq!(col["items"].as_array().unwrap().len(), 3);
        // run.json : statuts par nœud.
        let info: RunInfo =
            serde_json::from_str(&std::fs::read_to_string(dir.join("run.json")).unwrap()).unwrap();
        assert_eq!(info.nodes.get("fil"), Some(&NodeStatus::Done));
        assert_eq!(info.nodes.get("c"), Some(&NodeStatus::Done));
    }

    /// condition fausse -> `skipped` qui éteint la branche (sortie
    /// ignorée, run termine Done sans erreur).
    #[tokio::test]
    async fn pipeline_condition_fausse_skippe() {
        let data = tempfile::tempdir().unwrap();
        let tools = tempfile::tempdir().unwrap();
        let engine = Engine::demarrer(data.path().to_path_buf(), tools.path().to_path_buf());
        let mut rx = engine.subscribe();
        let p = Pipeline {
            name: "skip".into(),
            nodes: vec![
                node("v", NodeKind::Variable, &[("value", "x")]),
                node(
                    "c",
                    NodeKind::Condition,
                    &[("champ", "value"), ("op", "egal"), ("valeur", "autre")],
                ),
                node("out", NodeKind::Sortie, &[]),
            ],
            edges: vec![
                Edge {
                    from: PortRef {
                        node: "v".into(),
                        port: "value".into(),
                    },
                    to: PortRef {
                        node: "c".into(),
                        port: "donnees".into(),
                    },
                },
                Edge {
                    from: PortRef {
                        node: "c".into(),
                        port: "passe".into(),
                    },
                    to: PortRef {
                        node: "out".into(),
                        port: "resultats".into(),
                    },
                },
            ],
        };
        let (tx, rep) = tokio::sync::oneshot::channel();
        engine
            .tx
            .send(Command::Lancer {
                pipeline: p,
                reply: tx,
            })
            .await
            .unwrap();
        let run_id = rep.await.unwrap().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            assert!(std::time::Instant::now() < deadline, "timeout run");
            let ev = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
                .await
                .expect("pas d'événement")
                .unwrap();
            if let EngineEvent::RunFinished { status, .. } = ev {
                assert_eq!(status, RunStatus::Done);
                break;
            }
        }
        let f = data.path().join("runs").join(&run_id).join("run.json");
        let info: RunInfo = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(info.nodes.get("c"), Some(&NodeStatus::Skipped));
        assert_eq!(info.nodes.get("out"), Some(&NodeStatus::Skipped));
        assert!(info.erreurs.is_empty());
    }

    // ---- semer_depuis ----

    #[test]
    fn semer_importe_sans_ecraser() {
        let data = tempfile::tempdir().unwrap();
        let ex = tempfile::tempdir().unwrap();
        // Pipeline d'exemple valide.
        let p = Pipeline {
            name: "ex-test".into(),
            nodes: vec![node(
                "v",
                NodeKind::Variable,
                &[("nom", "x"), ("valeur", "1")],
            )],
            edges: vec![],
        };
        std::fs::write(
            ex.path().join("ex-test.json"),
            serde_json::to_string(&p).unwrap(),
        )
        .unwrap();
        // Fichiers ignorés : non-JSON + JSON invalide.
        std::fs::write(ex.path().join("lisezmoi.txt"), "coucou").unwrap();
        std::fs::write(ex.path().join("casse.json"), "{pas json").unwrap();

        let store = store::Store::new(data.path().to_path_buf());
        assert_eq!(store.semer_depuis(ex.path()), 1);
        assert_eq!(store.lister(), vec!["ex-test".to_string()]);
        // Un exemple modifié n'écrase pas la pipeline sauvegardée.
        let p2 = Pipeline {
            name: "ex-test".into(),
            nodes: vec![],
            edges: vec![],
        };
        std::fs::write(
            ex.path().join("ex-test.json"),
            serde_json::to_string(&p2).unwrap(),
        )
        .unwrap();
        assert_eq!(store.semer_depuis(ex.path()), 0);
        assert_eq!(store.charger("ex-test").unwrap().nodes.len(), 1);
        // Répertoire inexistant : 0, pas de panique.
        assert_eq!(store.semer_depuis(std::path::Path::new("/nope")), 0);
    }
}
