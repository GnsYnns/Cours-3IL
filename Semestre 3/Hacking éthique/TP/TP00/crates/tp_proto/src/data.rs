//! Charges utiles échangées entre nœuds (fichiers .json des outils).

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// ping_sweep : {"tool":"ping_sweep","date":"...","hotes":[...]}
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hote {
    pub ip: String,
    #[serde(default)]
    pub nom: String,
    pub latence_ms: Option<f64>,
    pub ttl: Option<u32>,
    #[serde(default)]
    pub os: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SweepFile {
    pub tool: String,
    #[serde(default)]
    pub date: String,
    pub hotes: Vec<Hote>,
}

// ---------------------------------------------------------------------------
// port_scan : {"tool":"port_scan","date":"...","ports":[...]}
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PortOuvert {
    pub ip: String,
    pub port: u16,
    #[serde(default)]
    pub service: String,
    pub latence_ms: Option<f64>,
    #[serde(default)]
    pub banniere: String,
    #[serde(default)]
    pub nom: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PortsFile {
    pub tool: String,
    #[serde(default)]
    pub date: String,
    pub ports: Vec<PortOuvert>,
}

// ---------------------------------------------------------------------------
// fuzzing_http : {"tool":"fuzzing_http","date":"...","url":"...",
//                  "resultats":[...]}
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chemin {
    pub chemin: String,
    pub code: u16,
    pub taille: u64,
    #[serde(default)]
    pub redirection: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FuzzFile {
    pub tool: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub url: String,
    pub resultats: Vec<Chemin>,
}

// ---------------------------------------------------------------------------
// vuln_scan / vuln_web : findings de vulnérabilités
// ---------------------------------------------------------------------------

/// Une vulnérabilité détectée.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vuln {
    /// Cible concernée (URL ou `ip:port`).
    pub cible: String,
    /// Produit/service concerné (ou "web" pour les sondes).
    pub produit: String,
    #[serde(default)]
    pub version: String,
    /// Nom de la vulnérabilité.
    pub vuln: String,
    #[serde(default)]
    pub cve: String,
    #[serde(default)]
    pub severite: String,
    #[serde(default)]
    pub refs: Vec<String>,
}

/// Document de sortie des nœuds de détection (port `vulns`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VulnFile {
    pub tool: String,
    #[serde(default)]
    pub date: String,
    pub vulns: Vec<Vuln>,
}

// ---------------------------------------------------------------------------
// Wordlists générées (port `wordlist` : wordlist_web / wordlist_profil)
// ---------------------------------------------------------------------------

/// Document de sortie d'un générateur de wordlist.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WordlistFile {
    pub tool: String,
    #[serde(default)]
    pub date: String,
    /// Origine des mots (URL crawlée ou résumé du profil).
    #[serde(default)]
    pub source: String,
    pub mots: Vec<String>,
    /// E-mails trouvés (wordlist_web --emails), informationnel.
    #[serde(default)]
    pub emails: Vec<String>,
}

// ---------------------------------------------------------------------------
// Nœud variable : {"value":"...","type":"..."}
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VariableFile {
    pub value: String,
    /// Type de la variable (ip, cidr, url…), métadonnée.
    #[serde(default, rename = "type")]
    pub ty: String,
}

/// Charge un fichier JSON typé produit par une étape précédente.
pub fn lire_json<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> anyhow::Result<T> {
    let f = std::fs::File::open(path)
        .map_err(|e| anyhow::anyhow!("lecture {} : {e}", path.display()))?;
    serde_json::from_reader(f)
        .map_err(|e| anyhow::anyhow!("JSON invalide {} : {e}", path.display()))
}
