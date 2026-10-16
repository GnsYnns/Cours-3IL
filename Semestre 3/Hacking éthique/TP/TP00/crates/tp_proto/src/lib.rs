//! tp_proto : contrat commun entre les outils, le moteur et l'IHM.
//!
//! - [`model`] : graphe de pipeline (nœuds, ports, arêtes, registre).
//! - [`validate`] : validation (cycles, types, entrées) + tri topologique.
//! - [`events`] : protocole NDJSON outil→moteur et enveloppe WS moteur→IHM.
//! - [`data`] : charges utiles JSON échangées entre nœuds.

pub mod data;
pub mod events;
pub mod model;
pub mod pred;
pub mod validate;

pub use data::*;
pub use events::*;
pub use model::*;
pub use pred::*;
pub use validate::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, kind: NodeKind) -> Node {
        Node {
            id: id.into(),
            kind,
            x: 0.0,
            y: 0.0,
            params: Default::default(),
        }
    }

    fn edge(f_node: &str, f_port: &str, t_node: &str, t_port: &str) -> Edge {
        Edge {
            from: PortRef {
                node: f_node.into(),
                port: f_port.into(),
            },
            to: PortRef {
                node: t_node.into(),
                port: t_port.into(),
            },
        }
    }

    fn pipeline_scan() -> Pipeline {
        Pipeline {
            name: "test".into(),
            nodes: vec![
                node("cidr", NodeKind::Variable),
                node("sweep", NodeKind::PingSweep),
                node("ports", NodeKind::PortScan),
                node("fuzz", NodeKind::FuzzingHttp),
            ],
            edges: vec![
                edge("cidr", "value", "sweep", "cible"),
                edge("sweep", "hotes", "ports", "hotes"),
                edge("ports", "ports_ouverts", "fuzz", "cibles"),
            ],
        }
    }

    #[test]
    fn pipeline_valide_passe() {
        assert!(validate(&pipeline_scan()).is_empty());
    }

    #[test]
    fn topo_ordre_respecte_dependances() {
        let ordre = topo_sort(&pipeline_scan()).unwrap();
        let pos = |id: &str| ordre.iter().position(|x| x == id).unwrap();
        assert!(pos("cidr") < pos("sweep"));
        assert!(pos("sweep") < pos("ports"));
        assert!(pos("ports") < pos("fuzz"));
    }

    #[test]
    fn cycle_detecte() {
        // topo_sort ignore les types : cycle structurel a -> b -> a.
        let mut p = Pipeline {
            name: "c".into(),
            nodes: vec![
                node("a", NodeKind::PingSweep),
                node("b", NodeKind::PingSweep),
            ],
            edges: vec![edge("a", "hotes", "b", "cible")],
        };
        assert!(topo_sort(&p).is_some());
        p.edges.push(edge("b", "hotes", "a", "cible"));
        assert_eq!(topo_sort(&p), None);
        assert!(validate(&p).contains(&GraphError::Cycle));
    }

    #[test]
    fn type_incompatible_detecte() {
        let mut p = pipeline_scan();
        // hotes (Hotes) -> cible (Text) : incompatible
        p.edges.push(edge("sweep", "hotes", "fuzz", "cibles"));
        let errs = validate(&p);
        assert!(
            errs.iter()
                .any(|e| matches!(e, GraphError::TypeIncompatible { .. }))
        );
    }

    #[test]
    fn port_inconnu_detecte() {
        let mut p = pipeline_scan();
        p.edges.push(edge("sweep", "inexistant", "ports", "hotes"));
        assert!(
            validate(&p)
                .iter()
                .any(|e| matches!(e, GraphError::PortInconnu { .. }))
        );
    }

    #[test]
    fn entree_manquante_detectee() {
        let mut p = pipeline_scan();
        p.edges.retain(|e| !(e.to.node == "sweep"));
        let errs = validate(&p);
        assert!(
            errs.iter()
                .any(|e| matches!(e, GraphError::EntreeManquante { node, .. } if node == "sweep"))
        );
    }

    #[test]
    fn entree_param_suffit() {
        let mut p = pipeline_scan();
        p.edges.retain(|e| !(e.to.node == "sweep"));
        p.nodes[1].params.insert("cible".into(), "127.0.0.1".into());
        assert!(validate(&p).is_empty());
    }

    #[test]
    fn id_duplique_detecte() {
        let mut p = pipeline_scan();
        p.nodes.push(node("sweep", NodeKind::PortScan));
        assert!(
            validate(&p)
                .iter()
                .any(|e| matches!(e, GraphError::NodeIdDuplique(id) if id == "sweep"))
        );
    }

    #[test]
    fn serde_aller_retour() {
        let p = pipeline_scan();
        let json = serde_json::to_string(&p).unwrap();
        let p2: Pipeline = serde_json::from_str(&json).unwrap();
        assert_eq!(p2.nodes.len(), 4);
        assert_eq!(p2.edges.len(), 3);
        assert!(validate(&p2).is_empty());
    }

    #[test]
    fn tool_event_ndjson() {
        let ev = ToolEvent::Progress {
            done: 3,
            total: 10,
            found: 1,
        };
        let s = serde_json::to_string(&ev).unwrap();
        assert_eq!(s, r#"{"ev":"progress","done":3,"total":10,"found":1}"#);
        let lu: ToolEvent = serde_json::from_str(&s).unwrap();
        assert!(matches!(lu, ToolEvent::Progress { done: 3, .. }));
    }

    #[test]
    fn sortie_accepte_tout_type() {
        let mut p = pipeline_scan();
        p.nodes.push(node("out", NodeKind::Sortie));
        p.edges.push(edge("fuzz", "resultats", "out", "resultats"));
        assert!(validate(&p).is_empty());

        // Any accepte aussi Text et Hotes.
        let mut p2 = Pipeline {
            name: "t".into(),
            nodes: vec![
                node("v", NodeKind::Variable),
                node("o", NodeKind::Sortie),
                node("s", NodeKind::PingSweep),
                node("o2", NodeKind::Sortie),
            ],
            edges: vec![
                edge("v", "value", "o", "resultats"),
                edge("s", "hotes", "o2", "resultats"),
            ],
        };
        // Le groupe « source » du nœud s (cible) doit être alimenté.
        p2.nodes[2].params.insert("cible".into(), "1.2.3.4".into());
        assert!(validate(&p2).is_empty());
    }

    #[test]
    fn sortie_sans_entree_detectee() {
        let p = Pipeline {
            name: "t".into(),
            nodes: vec![node("o", NodeKind::Sortie)],
            edges: vec![],
        };
        assert!(
            validate(&p)
                .iter()
                .any(|e| matches!(e, GraphError::EntreeManquante { node, .. } if node == "o"))
        );
    }

    #[test]
    fn variable_file_compat_ancien_json() {
        // Les anciens fichiers {"value":"..."} restent lisibles.
        let vf: VariableFile = serde_json::from_str(r#"{"value":"10.0.0.0/24"}"#).unwrap();
        assert_eq!(vf.value, "10.0.0.0/24");
        assert_eq!(vf.ty, "");
    }

    #[test]
    fn shell_session_types() {
        // shell_rev exige ip ET port (deux groupes distincts).
        let p = Pipeline {
            name: "t".into(),
            nodes: vec![node("rev", NodeKind::ShellRev)],
            edges: vec![],
        };
        let errs = validate(&p);
        assert!(
            errs.iter()
                .filter(|e| matches!(e, GraphError::EntreeManquante { node, .. } if node == "rev"))
                .count()
                == 2
        );
        // Params satisfaits -> valide.
        let mut p2 = p.clone();
        p2.nodes[0].params.insert("ip".into(), "10.0.0.5".into());
        p2.nodes[0].params.insert("port".into(), "4444".into());
        assert!(validate(&p2).is_empty());
    }

    #[test]
    fn session_connecte_terminal_et_script() {
        let mut p = Pipeline {
            name: "t".into(),
            nodes: vec![
                node("rev", NodeKind::ShellRev),
                node("term", NodeKind::Terminal),
                node("script", NodeKind::ScriptShell),
                node("out", NodeKind::Sortie),
            ],
            edges: vec![],
        };
        p.nodes[0].params.insert("ip".into(), "10.0.0.5".into());
        p.nodes[0].params.insert("port".into(), "4444".into());
        p.edges = vec![
            edge("rev", "terminal", "term", "session"),
            edge("rev", "script", "script", "session"),
            edge("script", "resultats", "out", "resultats"),
        ];
        assert!(validate(&p).is_empty());

        // Une sortie Text ne peut pas alimenter un port Session.
        p.nodes.push(node("v", NodeKind::Variable));
        p.edges.push(edge("v", "value", "term", "session"));
        assert!(
            validate(&p)
                .iter()
                .any(|e| matches!(e, GraphError::TypeIncompatible { .. }))
        );

        // `Any` n'accepte pas une session (ni dans un sens ni dans l'autre).
        assert!(!PortType::Session.compatible(PortType::Any));
        assert!(!PortType::Any.compatible(PortType::Session));
        assert!(PortType::Session.compatible(PortType::Session));
    }

    #[test]
    fn fichiers_donnees_serdes() {
        let sf = SweepFile {
            tool: "ping_sweep".into(),
            date: "x".into(),
            hotes: vec![Hote {
                ip: "10.0.0.1".into(),
                nom: "h".into(),
                latence_ms: Some(1.5),
                ttl: Some(64),
                os: "Linux/Unix".into(),
            }],
        };
        let s = serde_json::to_string(&sf).unwrap();
        let lu: SweepFile = serde_json::from_str(&s).unwrap();
        assert_eq!(lu.hotes[0].ip, "10.0.0.1");

        // Tolérance aux champs supplémentaires (évolution de format).
        let pf: PortsFile = serde_json::from_str(
            r#"{"tool":"port_scan","ports":[{"ip":"1.2.3.4","port":80,"service":"http","latence_ms":1.0,"banniere":"","nom":""}],"extra":true}"#,
        ).unwrap();
        assert_eq!(pf.ports[0].port, 80);
    }

    #[test]
    fn region_foreach_et_boucles_imbriquees() {
        // sweep -> fe -> fil -> col -> out : la région de `fe` = {fil}
        // (collecte est la frontière, exclue, tout comme `out`).
        let mut p = Pipeline {
            name: "t".into(),
            nodes: vec![
                node("sweep", NodeKind::PingSweep),
                node("fe", NodeKind::ForEach),
                node("fil", NodeKind::Filtre),
                node("col", NodeKind::Collecte),
                node("out", NodeKind::Sortie),
            ],
            edges: vec![
                edge("sweep", "hotes", "fe", "liste"),
                edge("fe", "item", "fil", "donnees"),
                edge("fil", "resultats", "col", "resultats"),
                edge("col", "resultats", "out", "resultats"),
            ],
        };
        p.nodes[0].params.insert("cible".into(), "127.0.0.1".into());
        let region = region_foreach(&p, "fe");
        assert_eq!(region.len(), 1);
        assert!(region.contains("fil"));
        assert!(validate(&p).is_empty());

        // Un foreach dans la région d'un autre foreach → erreur.
        p.nodes.push(node("fe2", NodeKind::ForEach));
        p.nodes.push(node("col2", NodeKind::Collecte));
        p.edges.push(edge("fil", "resultats", "fe2", "liste"));
        p.edges.push(edge("fe2", "item", "col2", "resultats"));
        let errs = validate(&p);
        assert!(
            errs.iter()
                .any(|e| matches!(e, GraphError::BoucleImbriquee(id) if id == "fe2")),
            "{errs:?}"
        );
    }

    /// Les pipelines d'exemple du dépôt doivent toujours être valides.
    #[test]
    fn exemples_valides() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemples");
        for f in std::fs::read_dir(&dir).unwrap() {
            let f = f.unwrap().path();
            if f.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let p: Pipeline = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
            let errs = validate(&p);
            assert!(errs.is_empty(), "{} : {errs:?}", f.display());
        }
    }
}
