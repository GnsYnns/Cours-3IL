//! Validation de graphe et tri topologique.

use crate::model::*;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Erreurs de validation d'une pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
    NodeIdDuplique(String),
    NoeudInconnu(String),
    PortInconnu {
        node: String,
        port: String,
    },
    TypeIncompatible {
        from: PortRef,
        to: PortRef,
    },
    EntreeManquante {
        node: String,
        group: String,
    },
    Cycle,
    /// Un `foreach` est placé dans la région d'un autre `foreach`
    /// (boucles imbriquées non supportées).
    BoucleImbriquee(String),
}

impl std::fmt::Display for GraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NodeIdDuplique(id) => write!(f, "id de nœud dupliqué : {id}"),
            Self::NoeudInconnu(id) => write!(f, "nœud inconnu référencé : {id}"),
            Self::PortInconnu { node, port } => {
                write!(f, "port '{port}' inexistant sur le nœud '{node}'")
            }
            Self::TypeIncompatible { from, to } => write!(
                f,
                "types incompatibles : {}.{} -> {}.{}",
                from.node, from.port, to.node, to.port
            ),
            Self::EntreeManquante { node, group } => {
                write!(f, "nœud '{node}' : aucune source pour le groupe '{group}'")
            }
            Self::Cycle => write!(f, "le graphe contient un cycle"),
            Self::BoucleImbriquee(id) => {
                write!(f, "nœud '{id}' : foreach imbriqué dans un autre foreach")
            }
        }
    }
}

impl std::error::Error for GraphError {}

fn port_spec(node: &Node, name: &str, dir: PortDir) -> Option<&'static PortSpec> {
    let spec = node.kind.spec();
    let ports = match dir {
        PortDir::In => spec.inputs,
        PortDir::Out => spec.outputs,
    };
    ports.iter().find(|p| p.name == name)
}

/// Valide une pipeline. Renvoie la liste des erreurs (vide = valide).
pub fn validate(p: &Pipeline) -> Vec<GraphError> {
    let mut erreurs = Vec::new();

    // 1. Unicité des ids
    let mut vus = HashSet::new();
    for n in &p.nodes {
        if !vus.insert(n.id.as_str()) {
            erreurs.push(GraphError::NodeIdDuplique(n.id.clone()));
        }
    }
    let par_id: HashMap<&str, &Node> = p.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    // 2. Arêtes : existence des nœuds/ports + compatibilité de types
    let mut entrees_alimentees: HashMap<(&str, &str), ()> = HashMap::new();
    for e in &p.edges {
        let (src, dst) = match (
            par_id.get(e.from.node.as_str()),
            par_id.get(e.to.node.as_str()),
        ) {
            (Some(s), Some(d)) => (*s, *d),
            (None, _) => {
                erreurs.push(GraphError::NoeudInconnu(e.from.node.clone()));
                continue;
            }
            (_, None) => {
                erreurs.push(GraphError::NoeudInconnu(e.to.node.clone()));
                continue;
            }
        };
        let sp = port_spec(src, &e.from.port, PortDir::Out);
        let dp = port_spec(dst, &e.to.port, PortDir::In);
        match (sp, dp) {
            (None, _) => erreurs.push(GraphError::PortInconnu {
                node: e.from.node.clone(),
                port: e.from.port.clone(),
            }),
            (_, None) => erreurs.push(GraphError::PortInconnu {
                node: e.to.node.clone(),
                port: e.to.port.clone(),
            }),
            (Some(s), Some(d)) => {
                if !s.ty.compatible(d.ty) {
                    erreurs.push(GraphError::TypeIncompatible {
                        from: e.from.clone(),
                        to: e.to.clone(),
                    });
                } else {
                    entrees_alimentees.insert((e.to.node.as_str(), e.to.port.as_str()), ());
                }
            }
        }
    }

    // 3. Chaque groupe d'entrée d'un nœud outil doit être alimenté :
    //    au moins un port du groupe connecté ou son paramètre éponyme rempli.
    for n in &p.nodes {
        let spec = n.kind.spec();
        let mut groupes: Vec<&str> = Vec::new();
        for port in spec.inputs {
            if !port.group.is_empty() && !groupes.contains(&port.group) {
                groupes.push(port.group);
            }
        }
        for g in groupes {
            let satisfait = spec
                .inputs
                .iter()
                .filter(|port| port.group == g)
                .any(|port| {
                    entrees_alimentees.contains_key(&(n.id.as_str(), port.name))
                        || n.params
                            .get(port.name)
                            .is_some_and(|v| !v.trim().is_empty())
                });
            if !satisfait {
                erreurs.push(GraphError::EntreeManquante {
                    node: n.id.clone(),
                    group: g.to_string(),
                });
            }
        }
    }

    // 4. Acyclicité
    if topo_sort(p).is_none() {
        erreurs.push(GraphError::Cycle);
    }

    // 5. Pas de foreach imbriqué : la région d'un foreach ne doit pas
    //    contenir un autre foreach.
    for n in p.nodes.iter().filter(|n| n.kind == NodeKind::ForEach) {
        for id in region_foreach(p, &n.id) {
            if par_id
                .get(id.as_str())
                .is_some_and(|d| d.kind == NodeKind::ForEach)
            {
                erreurs.push(GraphError::BoucleImbriquee(id.clone()));
            }
        }
    }
    erreurs
}

/// Région d'un nœud `foreach` : ses descendants en s'arrêtant aux
/// frontières `collecte` (les nœuds `collecte` ne font pas partie de la
/// région). Ces nœuds seront exécutés une fois par item.
pub fn region_foreach(p: &Pipeline, fe_id: &str) -> HashSet<String> {
    let par_id: HashMap<&str, &Node> = p.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut region = HashSet::new();
    let mut pile = vec![fe_id.to_string()];
    while let Some(cur) = pile.pop() {
        for e in p.edges.iter().filter(|e| e.from.node == cur) {
            let dst = e.to.node.as_str();
            if par_id
                .get(dst)
                .is_some_and(|n| n.kind == NodeKind::Collecte)
            {
                continue;
            }
            if region.insert(dst.to_string()) {
                pile.push(dst.to_string());
            }
        }
    }
    region
}

/// Tri topologique (Kahn). Renvoie les ids dans un ordre d'exécution
/// valide, ou `None` si le graphe contient un cycle.
pub fn topo_sort(p: &Pipeline) -> Option<Vec<String>> {
    let mut degre: BTreeMap<&str, usize> = p.nodes.iter().map(|n| (n.id.as_str(), 0)).collect();
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    let ids: HashSet<&str> = p.nodes.iter().map(|n| n.id.as_str()).collect();
    for e in &p.edges {
        if ids.contains(e.from.node.as_str()) && ids.contains(e.to.node.as_str()) {
            adj.entry(e.from.node.as_str())
                .or_default()
                .push(e.to.node.as_str());
            *degre.entry(e.to.node.as_str()).or_insert(0) += 1;
        }
    }
    let mut file: VecDeque<&str> = degre
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(id, _)| *id)
        .collect();
    let mut ordre = Vec::with_capacity(p.nodes.len());
    while let Some(id) = file.pop_front() {
        ordre.push(id.to_string());
        for s in adj.get(id).cloned().unwrap_or_default() {
            let d = degre.get_mut(s).unwrap();
            *d -= 1;
            if *d == 0 {
                file.push_back(s);
            }
        }
    }
    (ordre.len() == p.nodes.len()).then_some(ordre)
}

/// Ensemble des nœuds directement prêts à partir dont toutes les
/// dépendances sont satisfaites. Utilisé par l'exécution parallèle.
pub fn dependances(p: &Pipeline) -> HashMap<String, Vec<String>> {
    let mut deps: HashMap<String, Vec<String>> =
        p.nodes.iter().map(|n| (n.id.clone(), Vec::new())).collect();
    for e in &p.edges {
        deps.entry(e.to.node.clone())
            .or_default()
            .push(e.from.node.clone());
    }
    deps
}
