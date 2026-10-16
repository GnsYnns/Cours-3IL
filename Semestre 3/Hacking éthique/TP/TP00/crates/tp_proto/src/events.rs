//! Protocole d'événements : flux NDJSON des outils et enveloppe WebSocket.

use serde::{Deserialize, Serialize};

/// État d'un nœud pendant une exécution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeStatus {
    Pending,
    Running,
    Paused,
    Done,
    Failed,
    Stopped,
    /// Branche coupée par un `condition` faux (ou descendant d'un tel
    /// nœud) : le nœud n'a pas été exécuté, sans que ce soit un échec.
    Skipped,
}

/// État global d'une exécution de pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Running,
    Done,
    Failed,
    Stopped,
}

/// Événement émis par un outil (une ligne JSON sur stdout, flag `--events -`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "ev", rename_all = "snake_case")]
pub enum ToolEvent {
    /// Début du scan.
    Start {
        tool: String,
        total: u64,
        desc: String,
    },
    /// Progression périodique.
    Progress { done: u64, total: u64, found: u64 },
    /// Un résultat trouvé (hôte actif, port ouvert, chemin…).
    Hit { data: serde_json::Value },
    /// Ligne de log libre.
    Log { level: String, msg: String },
    /// Scan terminé (ou interrompu avec sauvegarde).
    Done {
        found: u64,
        ms: u64,
        out: Option<String>,
        json_out: Option<String>,
        interrupted: bool,
    },
    /// Le nœud fournit un service prêt (socket ouverte, listener bindé) :
    /// les nœuds dépendants peuvent démarrer avant son `done`.
    Ready,
    /// Erreur fatale.
    Error { msg: String },
}

/// Enveloppe des événements du moteur vers l'IHM (WebSocket).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EngineEvent {
    RunStarted {
        run_id: String,
        pipeline: String,
    },
    RunFinished {
        run_id: String,
        status: RunStatus,
    },
    NodeStarted {
        run_id: String,
        node_id: String,
    },
    NodeEvent {
        run_id: String,
        node_id: String,
        event: ToolEvent,
    },
    NodeFinished {
        run_id: String,
        node_id: String,
        status: NodeStatus,
    },
    /// Sortie brute d'une session shell (flux terminal, UTF-8 lossy).
    TermOut {
        run_id: String,
        /// Id du nœud shell_rev propriétaire de la session.
        node_id: String,
        data: String,
    },
}

/// Commande envoyée par l'IHM vers le moteur via WebSocket.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientCmd {
    /// Entrée clavier pour une session shell.
    /// `node_id` : id du nœud terminal cible.
    TermIn {
        run_id: String,
        node_id: String,
        data: String,
    },
}
