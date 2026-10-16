//! Accès API REST + WebSocket du moteur (wasm only à l'usage).

use serde::Serialize;
use serde::de::DeserializeOwned;

fn base() -> String {
    let loc = web_sys::window().unwrap().location();
    let host = loc.host().unwrap_or_else(|_| "localhost:8000".into());
    let proto = loc.protocol().unwrap_or_else(|_| "http:".into());
    format!("{proto}//{host}")
}

async fn req_json<T: DeserializeOwned>(method: &str, path: &str) -> Result<T, String> {
    let r = match method {
        "GET" => gloo_net::http::Request::get(&format!("{}{}", base(), path)),
        "DELETE" => gloo_net::http::Request::delete(&format!("{}{}", base(), path)),
        _ => return Err(format!("méthode {method} sans corps non gérée")),
    }
    .send()
    .await
    .map_err(|e| format!("{e}"))?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status()));
    }
    r.json().await.map_err(|e| format!("{e}"))
}

async fn post_json<B: Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, String> {
    let r = gloo_net::http::Request::post(&format!("{}{}", base(), path))
        .json(body)
        .map_err(|e| format!("{e}"))?
        .send()
        .await
        .map_err(|e| format!("{e}"))?;
    if !r.ok() {
        let txt = r.text().await.unwrap_or_default();
        return Err(format!("HTTP {} : {txt}", r.status()));
    }
    r.json().await.map_err(|e| format!("{e}"))
}

async fn post_vide(path: &str) -> Result<(), String> {
    let r = gloo_net::http::Request::post(&format!("{}{}", base(), path))
        .send()
        .await
        .map_err(|e| format!("{e}"))?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status()));
    }
    Ok(())
}

pub async fn liste_pipelines() -> Result<Vec<String>, String> {
    req_json("GET", "/api/pipelines").await
}

pub async fn charger_pipeline(nom: &str) -> Result<tp_proto::Pipeline, String> {
    req_json("GET", &format!("/api/pipelines/{nom}")).await
}

pub async fn sauver_pipeline(p: &tp_proto::Pipeline) -> Result<tp_proto::Pipeline, String> {
    post_json("/api/pipelines", p).await
}

pub async fn supprimer_pipeline(nom: &str) -> Result<(), String> {
    let _: serde_json::Value = req_json("DELETE", &format!("/api/pipelines/{nom}")).await?;
    Ok(())
}

#[derive(serde::Deserialize)]
pub struct RunResponse {
    pub run_id: String,
}

#[derive(serde::Serialize)]
struct RunReq<'a> {
    pipeline: &'a tp_proto::Pipeline,
}

pub async fn lancer(p: &tp_proto::Pipeline) -> Result<RunResponse, String> {
    post_json("/api/runs", &RunReq { pipeline: p }).await
}

pub async fn stopper(run_id: &str) -> Result<(), String> {
    post_vide(&format!("/api/runs/{run_id}/stop")).await
}

pub async fn pause_node(run_id: &str, node_id: &str) -> Result<(), String> {
    post_vide(&format!("/api/nodes/{run_id}/{node_id}/pause")).await
}

pub async fn resume_node(run_id: &str, node_id: &str) -> Result<(), String> {
    post_vide(&format!("/api/nodes/{run_id}/{node_id}/resume")).await
}

/// Charge l'artefact JSON d'un nœud d'un run (manifeste de sortie…).
pub async fn fichier_json(run_id: &str, node_id: &str) -> Result<serde_json::Value, String> {
    req_json(
        "GET",
        &format!("/api/runs/{run_id}/files/{node_id}?ext=json"),
    )
    .await
}

/// URL de téléchargement d'un artefact de nœud (`?ext=json|txt`).
pub fn url_fichier(run_id: &str, node_id: &str, ext: &str) -> String {
    format!("{}/api/runs/{run_id}/files/{node_id}?ext={ext}", base())
}

// ---------------------------------------------------------------------------
// Wordlists
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Clone)]
pub struct WordlistInfo {
    pub nom: String,
    #[allow(dead_code)]
    pub taille: u64,
}

/// Liste les fichiers d'un répertoire géré (`/api/wordlists`, `/api/exploits`).
pub async fn fichiers(base_api: &str) -> Result<Vec<WordlistInfo>, String> {
    req_json("GET", base_api).await
}

/// Lit le contenu d'un fichier géré (pour édition).
pub async fn lire_fichier(base_api: &str, nom: &str) -> Result<String, String> {
    let r = gloo_net::http::Request::get(&format!("{}{base_api}/{nom}", base()))
        .send()
        .await
        .map_err(|e| format!("{e}"))?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status()));
    }
    r.text().await.map_err(|e| format!("{e}"))
}

/// Crée ou écrase un fichier géré (upload + sauvegarde d'édition).
pub async fn ecrire_fichier(base_api: &str, nom: &str, contenu: &str) -> Result<(), String> {
    let r = gloo_net::http::Request::put(&format!("{}{base_api}/{nom}", base()))
        .header("content-type", "text/plain")
        .body(contenu)
        .map_err(|e| format!("{e}"))?
        .send()
        .await
        .map_err(|e| format!("{e}"))?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status()));
    }
    Ok(())
}

/// Supprime un fichier géré (réponse vide → pas de req_json).
pub async fn supprimer_fichier(base_api: &str, nom: &str) -> Result<(), String> {
    let r = gloo_net::http::Request::delete(&format!("{}{base_api}/{nom}", base()))
        .send()
        .await
        .map_err(|e| format!("{e}"))?;
    if !r.ok() {
        return Err(format!("HTTP {}", r.status()));
    }
    Ok(())
}

/// URL WebSocket du flux d'événements (même hôte).
pub fn ws_url() -> String {
    let loc = web_sys::window().unwrap().location();
    let host = loc.host().unwrap_or_else(|_| "localhost:8000".into());
    let proto = loc.protocol().unwrap_or_else(|_| "http:".into());
    let ws = if proto == "https:" { "wss" } else { "ws" };
    format!("{ws}://{host}/ws")
}
