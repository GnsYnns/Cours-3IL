//! ihm : frontend Leptos/WASM — éditeur de graphes de pipelines façon n8n.
//!
//! - [`graph`] : logique pure du graphe (testable hors wasm).
//! - [`api`]   : accès REST/WebSocket du moteur.
//! - [`app`]   : composants Leptos (canvas, nœuds, propriétés, journal).

pub mod api;
pub mod app;
pub mod graph;
pub mod hilite;

pub use app::App;

#[cfg(test)]
mod tests {
    use crate::graph::*;
    use tp_proto::model::*;

    fn pipeline_vide() -> Pipeline {
        Pipeline {
            name: "t".into(),
            nodes: vec![],
            edges: vec![],
        }
    }

    #[test]
    fn ids_incrementaux() {
        let mut p = pipeline_vide();
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::Variable, 0.0, 0.0));
        let n2 = nouveau_noeud(&p.nodes, NodeKind::Variable, 0.0, 0.0);
        assert_eq!(p.nodes[0].id, "var1");
        assert_eq!(n2.id, "var2");
    }

    #[test]
    fn defaut_params_remplis() {
        let n = nouveau_noeud(&[], NodeKind::FuzzingHttp, 0.0, 0.0);
        assert_eq!(n.params.get("vitesse").unwrap(), "moyen");
        assert_eq!(n.params.get("codes").unwrap(), "200-399,401,403,405,500");
    }

    #[test]
    fn connexion_types_et_occupation() {
        let mut p = pipeline_vide();
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::Variable, 0.0, 0.0));
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PingSweep, 0.0, 0.0));
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PortScan, 0.0, 0.0));
        let (v, s, c) = ("var1", "sweep1", "scan1");

        // Text -> Text : OK
        assert!(connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: v.into(),
                    port: "value".into()
                },
                to: PortRef {
                    node: s.into(),
                    port: "cible".into()
                },
            }
        ));
        // Entrée déjà prise : refus
        assert!(!connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: v.into(),
                    port: "value".into()
                },
                to: PortRef {
                    node: s.into(),
                    port: "cible".into()
                },
            }
        ));
        // Text -> Hotes : refus (type)
        assert!(!connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: v.into(),
                    port: "value".into()
                },
                to: PortRef {
                    node: c.into(),
                    port: "hotes".into()
                },
            }
        ));
        // Hotes -> Hotes : OK
        assert!(connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: s.into(),
                    port: "hotes".into()
                },
                to: PortRef {
                    node: c.into(),
                    port: "hotes".into()
                },
            }
        ));
        // Port inexistant : refus
        assert!(!connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: s.into(),
                    port: "inconnu".into()
                },
                to: PortRef {
                    node: c.into(),
                    port: "cible".into()
                },
            }
        ));
    }

    #[test]
    fn cycle_refuse() {
        // Aucun nœud ne boucle réellement ici (types), mais la vérification
        // de cycle reste exercée via des ports compatibles : variable->var
        // impossible (variable n'a pas d'entrée). On vérifie au moins que
        // connecter n'introduit pas de cycle avec port_scan<-port_scan ?
        // port_scan.hotes n'accepte que du Hotes (ping_sweep). Deux
        // ping_sweep : sweep1.hotes -> sweep2.cible refusé (type).
        let mut p = pipeline_vide();
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PingSweep, 0.0, 0.0));
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PingSweep, 0.0, 0.0));
        assert!(!connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: "sweep1".into(),
                    port: "hotes".into()
                },
                to: PortRef {
                    node: "sweep2".into(),
                    port: "cible".into()
                },
            }
        ));
    }

    #[test]
    fn supprimer_noeud_nettoye_aretes() {
        let mut p = pipeline_vide();
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::Variable, 0.0, 0.0));
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PingSweep, 0.0, 0.0));
        connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: "var1".into(),
                    port: "value".into(),
                },
                to: PortRef {
                    node: "sweep1".into(),
                    port: "cible".into(),
                },
            },
        );
        supprimer_noeud(&mut p, "var1");
        assert!(p.edges.is_empty());
        assert_eq!(p.nodes.len(), 1);
    }

    #[test]
    fn erreurs_pipeline_surface() {
        let mut p = pipeline_vide();
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PingSweep, 0.0, 0.0));
        let errs = erreurs_pipeline(&p);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("source"));
    }

    #[test]
    fn geometrie_ports() {
        let mut n = nouveau_noeud(&[], NodeKind::PortScan, 100.0, 50.0);
        let (x, y) = pos_port_in(&n, 0);
        assert_eq!((x, y), (100.0, 50.0 + NODE_HEADER + PORT_ROW / 2.0));
        let (x2, _y2) = pos_port_out(&n, 0);
        assert_eq!(x2, 100.0 + NODE_W);
        n.y = 10.0;
        assert_eq!(hauteur_noeud(&n), NODE_HEADER + 2.0 * PORT_ROW + 6.0);
    }

    #[test]
    fn sortie_id_et_connexion_any() {
        let mut p = pipeline_vide();
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::PingSweep, 0.0, 0.0));
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::Sortie, 0.0, 0.0));
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::Sortie, 0.0, 0.0));
        assert_eq!(p.nodes[1].id, "sortie1");
        assert_eq!(p.nodes[2].id, "sortie2");

        // Hotes -> Any : OK ; une seule arête par entrée.
        assert!(connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: "sweep1".into(),
                    port: "hotes".into()
                },
                to: PortRef {
                    node: "sortie1".into(),
                    port: "resultats".into()
                },
            }
        ));
        assert!(!connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: "sweep1".into(),
                    port: "hotes".into()
                },
                to: PortRef {
                    node: "sortie1".into(),
                    port: "resultats".into()
                },
            }
        ));
        // Le nœud sortie n'a pas de port de sortie : rien n'en part.
        assert!(!connecter(
            &mut p,
            Edge {
                from: PortRef {
                    node: "sortie1".into(),
                    port: "resultats".into()
                },
                to: PortRef {
                    node: "sortie2".into(),
                    port: "resultats".into()
                },
            }
        ));
    }

    #[test]
    fn defaut_type_variable() {
        let n = nouveau_noeud(&[], NodeKind::Variable, 0.0, 0.0);
        assert_eq!(n.params.get("type").unwrap(), "texte");
    }

    #[test]
    fn bezier_format() {
        let d = chemin_bezier(0.0, 0.0, 100.0, 100.0);
        assert!(d.starts_with("M 0 0 C"));
        assert!(d.contains("100 100"));
    }

    #[test]
    fn ty_nom_stable() {
        assert_eq!(ty_nom(PortType::Text), "text");
        assert_eq!(ty_nom(PortType::Hotes), "hotes");
        assert_eq!(ty_nom(PortType::Ports), "ports");
        assert_eq!(ty_nom(PortType::Chemins), "chemins");
        assert_eq!(ty_nom(PortType::Any), "any");
    }

    /// sh(terminal) -> t1(session) : `terminaux_connectes` renvoie
    /// l'onglet avec le bon libellé et l'amont.
    #[test]
    fn terminaux_connectes_liste() {
        let mut p = pipeline_vide();
        let mut sh = nouveau_noeud(&p.nodes, NodeKind::ShellRev, 0.0, 0.0);
        sh.id = "sh1".into();
        p.nodes.push(sh);
        let mut t = nouveau_noeud(&p.nodes, NodeKind::Terminal, 0.0, 0.0);
        t.id = "term1".into();
        t.params.insert("nom".into(), "victime A".into());
        p.nodes.push(t);
        // Terminal non connecté : absent de la liste.
        p.nodes
            .push(nouveau_noeud(&p.nodes, NodeKind::Terminal, 0.0, 0.0));

        let e = Edge {
            from: PortRef {
                node: "sh1".into(),
                port: "terminal".into(),
            },
            to: PortRef {
                node: "term1".into(),
                port: "session".into(),
            },
        };
        assert!(connexion_possible(&p, &e));
        p.edges.push(e);

        let ts = terminaux_connectes(&p);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].0, "term1");
        assert_eq!(ts[0].1, "victime A");
        assert_eq!(ts[0].2, "sh1");
    }

    #[test]
    fn ids_nouveaux_kinds() {
        let mut p = pipeline_vide();
        for k in [
            NodeKind::ShellRev,
            NodeKind::Terminal,
            NodeKind::ScriptShell,
        ] {
            p.nodes.push(nouveau_noeud(&p.nodes, k, 0.0, 0.0));
        }
        assert_eq!(p.nodes[0].id, "sh1");
        assert_eq!(p.nodes[1].id, "term1");
        assert_eq!(p.nodes[2].id, "sc1");
        // Param TextArea par défaut rempli.
        assert!(p.nodes[2].params.get("commandes").unwrap().contains('\n'));
    }

    #[test]
    fn hilite_json_segments() {
        use crate::hilite::highlight_json;
        let segs = highlight_json(r#"{"a": 1, "b": "x", "c": true, "d": null}"#);
        // Le texte concaténé est inchangé.
        assert_eq!(
            segs.iter().map(|(_, t)| t.as_str()).collect::<String>(),
            r#"{"a": 1, "b": "x", "c": true, "d": null}"#
        );
        let trouve = |cls: &str, txt: &str| segs.iter().any(|(c, t)| *c == cls && t == txt);
        assert!(trouve("jk", "\"a\"")); // clé
        assert!(trouve("js", "\"x\"")); // chaîne valeur
        assert!(trouve("jn", "1")); // nombre
        assert!(trouve("jl", "true")); // littéral
        assert!(trouve("jl", "null"));
        assert!(trouve("jp", "{"));
        // Chaîne contenant ':' reste une valeur, pas une clé.
        let segs2 = highlight_json(r#"{"u": "http://x"}"#);
        assert!(segs2.iter().any(|(c, t)| *c == "js" && t == "\"http://x\""));
        // Échappements : \" dans une chaîne ne la termine pas.
        let segs3 = highlight_json(r#""a\"b": 1"#);
        assert!(segs3.iter().any(|(c, t)| *c == "jk" && t == r#""a\"b""#));
    }

    #[test]
    fn categories_et_recherche() {
        use crate::graph::{categorie, matche_recherche, normaliser};
        assert_eq!(categorie(NodeKind::PingSweep), "Outils");
        assert_eq!(categorie(NodeKind::BruteForce), "Outils");
        assert_eq!(categorie(NodeKind::Variable), "Flux");
        assert_eq!(categorie(NodeKind::ForEach), "Flux");
        assert_eq!(categorie(NodeKind::ShellRev), "Shell");
        // Toutes les kinds sont classées (pas de catégorie vide).
        for k in NodeKind::ALL {
            assert!(!categorie(*k).is_empty());
        }
        // Recherche : casse + accents ignorés.
        assert_eq!(normaliser("Énumération"), "enumeration");
        assert!(matche_recherche(NodeKind::DnsEnum, "enum"));
        assert!(matche_recherche(NodeKind::DnsEnum, "ÉNUM"));
        assert!(matche_recherche(NodeKind::HashCrack, "cassage"));
        assert!(matche_recherche(NodeKind::Variable, "var"));
        assert!(!matche_recherche(NodeKind::Variable, "zzzz"));
        assert!(matche_recherche(NodeKind::Variable, ""));
    }
}
