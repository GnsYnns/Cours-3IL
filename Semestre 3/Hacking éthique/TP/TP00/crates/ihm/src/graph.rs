//! Logique de graphe pure (testable hors wasm) : manipulation des
//! nœuds/arêtes, génération d'ids, conversion UI -> Pipeline.

use tp_proto::model::*;
use tp_proto::validate::{topo_sort, validate};

/// Compteur d'ids (variable1, sweep2…).
pub fn prochain_id(nodes: &[Node], kind: NodeKind) -> String {
    let base = match kind {
        NodeKind::Variable => "var",
        NodeKind::PingSweep => "sweep",
        NodeKind::PortScan => "scan",
        NodeKind::FuzzingHttp => "fuzz",
        NodeKind::Sortie => "sortie",
        NodeKind::ShellRev => "sh",
        NodeKind::Terminal => "term",
        NodeKind::ScriptShell => "sc",
        NodeKind::Victime => "vic",
        NodeKind::Filtre => "fil",
        NodeKind::Condition => "cond",
        NodeKind::ForEach => "fe",
        NodeKind::Collecte => "col",
        NodeKind::HashCrack => "hc",
        NodeKind::DnsEnum => "dns",
        NodeKind::BruteForce => "bf",
        NodeKind::WebCrawler => "crawl",
        NodeKind::Fingerprint => "fp",
        NodeKind::NcListen => "nc",
        NodeKind::VulnScan => "vs",
        NodeKind::VulnWeb => "vw",
        NodeKind::ExploitAuto => "ea",
        NodeKind::ExploitRun => "er",
        NodeKind::WordlistWeb => "ww",
        NodeKind::WordlistProfil => "wp",
    };
    let mut i = 1;
    while nodes.iter().any(|n| n.id == format!("{base}{i}")) {
        i += 1;
    }
    format!("{base}{i}")
}

/// Crée un nœud avec les paramètres par défaut de sa spec.
pub fn nouveau_noeud(nodes: &[Node], kind: NodeKind, x: f64, y: f64) -> Node {
    Node {
        id: prochain_id(nodes, kind),
        kind,
        x,
        y,
        params: kind
            .spec()
            .params
            .iter()
            .map(|p| (p.name.to_string(), p.default.to_string()))
            .collect(),
    }
}

/// Vrai si l'arête est autorisée : ports existants, types compatibles,
/// entrée pas déjà prise, pas de cycle introduit.
pub fn connexion_possible(p: &Pipeline, e: &Edge) -> bool {
    let trouve = |id: &str| p.nodes.iter().find(|n| n.id == id);
    let (Some(src), Some(dst)) = (trouve(&e.from.node), trouve(&e.to.node)) else {
        return false;
    };
    if src.id == dst.id {
        return false;
    }
    let spec_out = src
        .kind
        .spec()
        .outputs
        .iter()
        .find(|s| s.name == e.from.port);
    let spec_in = dst.kind.spec().inputs.iter().find(|s| s.name == e.to.port);
    let (Some(so), Some(si)) = (spec_out, spec_in) else {
        return false;
    };
    if !so.ty.compatible(si.ty) {
        return false;
    }
    // Entrée déjà alimentée ?
    if p.edges
        .iter()
        .any(|x| x.to.node == e.to.node && x.to.port == e.to.port)
    {
        return false;
    }
    // Introduirait un cycle ?
    let mut essai = p.clone();
    essai.edges.push(e.clone());
    topo_sort(&essai).is_some()
}

/// Nom CSS du type de port (couleur dans l'IHM).
pub fn ty_nom(t: PortType) -> &'static str {
    match t {
        PortType::Text => "text",
        PortType::Hotes => "hotes",
        PortType::Ports => "ports",
        PortType::Chemins => "chemins",
        PortType::Any => "any",
        PortType::Session => "session",
        PortType::Vulns => "vulns",
        PortType::Wordlist => "wordlist",
    }
}

/// Terminaux de la pipeline connectés à une session amont :
/// `(id_nœud_terminal, libellé_onglet, id_shell_rev_amont)`.
pub fn terminaux_connectes(p: &Pipeline) -> Vec<(String, String, String)> {
    p.nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Terminal)
        .filter_map(|t| {
            let e = p
                .edges
                .iter()
                .find(|e| e.to.node == t.id && e.to.port == "session")?;
            let label = t
                .params
                .get("nom")
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| t.id.clone());
            Some((t.id.clone(), label, e.from.node.clone()))
        })
        .collect()
}

/// Ajoute l'arête si autorisée. Renvoie vrai si ajoutée.
pub fn connecter(p: &mut Pipeline, e: Edge) -> bool {
    if connexion_possible(p, &e) {
        p.edges.push(e);
        true
    } else {
        false
    }
}

/// Supprime un nœud et ses arêtes.
pub fn supprimer_noeud(p: &mut Pipeline, id: &str) {
    p.nodes.retain(|n| n.id != id);
    p.edges.retain(|e| e.from.node != id && e.to.node != id);
}

/// Supprime l'arête arrivant sur (node, port).
pub fn deconnecter(p: &mut Pipeline, node: &str, port: &str) {
    p.edges
        .retain(|e| !(e.to.node == node && e.to.port == port));
}

/// Erreurs de validation lisibles pour l'IHM.
pub fn erreurs_pipeline(p: &Pipeline) -> Vec<String> {
    validate(p).iter().map(|e| e.to_string()).collect()
}

/// Groupe d'affichage d'un type de nœud dans la palette.
pub fn categorie(k: NodeKind) -> &'static str {
    match k {
        NodeKind::PingSweep
        | NodeKind::PortScan
        | NodeKind::FuzzingHttp
        | NodeKind::HashCrack
        | NodeKind::DnsEnum
        | NodeKind::BruteForce
        | NodeKind::WebCrawler
        | NodeKind::Fingerprint
        | NodeKind::VulnScan
        | NodeKind::VulnWeb
        | NodeKind::ExploitAuto
        | NodeKind::ExploitRun
        | NodeKind::WordlistWeb
        | NodeKind::WordlistProfil => "Outils",
        NodeKind::Variable
        | NodeKind::Filtre
        | NodeKind::Condition
        | NodeKind::ForEach
        | NodeKind::Collecte
        | NodeKind::Sortie => "Flux",
        NodeKind::Victime
        | NodeKind::ShellRev
        | NodeKind::Terminal
        | NodeKind::ScriptShell
        | NodeKind::NcListen => "Shell",
    }
}

/// Minuscule + supprime les diacritiques usuels (recherche palette).
pub fn normaliser(s: &str) -> String {
    s.chars()
        .map(|c| {
            c.to_lowercase().next().map(|m| match m {
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'à' | 'â' | 'ä' => 'a',
                'î' | 'ï' => 'i',
                'ô' | 'ö' => 'o',
                'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                _ => m,
            })
        })
        .collect::<Option<String>>()
        .unwrap_or_default()
}

/// Vrai si le nœud `k` correspond à la recherche `q` (label ou kind).
pub fn matche_recherche(k: NodeKind, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    let q = normaliser(q);
    normaliser(k.spec().label).contains(&q) || normaliser(&format!("{:?}", k)).contains(&q)
}

// ---------------------------------------------------------------------------
// Géométrie du canvas (constantes partagées avec le rendu)
// ---------------------------------------------------------------------------

pub const NODE_W: f64 = 170.0;
pub const NODE_HEADER: f64 = 30.0;
pub const PORT_ROW: f64 = 24.0;

/// Centre d'un port d'entrée (index i) du nœud en coordonnées monde.
pub fn pos_port_in(n: &Node, i: usize) -> (f64, f64) {
    (
        n.x,
        n.y + NODE_HEADER + i as f64 * PORT_ROW + PORT_ROW / 2.0,
    )
}

/// Centre d'un port de sortie (index i) du nœud.
pub fn pos_port_out(n: &Node, i: usize) -> (f64, f64) {
    (
        n.x + NODE_W,
        n.y + NODE_HEADER + i as f64 * PORT_ROW + PORT_ROW / 2.0,
    )
}

/// Hauteur d'un nœud selon son nombre de ports.
pub fn hauteur_noeud(n: &Node) -> f64 {
    let nb = n.kind.spec().inputs.len().max(n.kind.spec().outputs.len());
    NODE_HEADER + (nb.max(1) as f64) * PORT_ROW + 6.0
}

/// Chemin SVG bézier d'une arête entre deux points.
pub fn chemin_bezier(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    let dx = ((x2 - x1).abs() / 2.0).clamp(30.0, 120.0);
    format!(
        "M {x1} {y1} C {} {y1}, {} {y2}, {x2} {y2}",
        x1 + dx,
        x2 - dx
    )
}
