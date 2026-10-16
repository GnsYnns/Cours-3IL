//! Sauvegarde / reprise d'état de scan (interruption Ctrl+C).

use anyhow::Context;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use std::path::Path;

/// État sérialisé d'un scan interrompu.
///
/// `T` = type d'une tâche restante, `R` = type d'un résultat déjà obtenu.
/// `extra` accueille les champs propres à chaque outil (url, codes…).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EtatScan<T, R> {
    pub restantes: Vec<T>,
    pub resultats: Vec<R>,
    pub scannes: u64,
    pub total: u64,
    pub sortie: String,
    pub vitesse: String,
    #[serde(default)]
    pub extra: BTreeMap<String, serde_json::Value>,
    pub date: String,
}

impl<T: Serialize, R: Serialize> EtatScan<T, R> {
    /// Écrit l'état en JSON (indenté) dans `fichier`.
    pub fn sauvegarder(&self, fichier: &Path) -> anyhow::Result<()> {
        let f = std::fs::File::create(fichier)
            .with_context(|| format!("création de {}", fichier.display()))?;
        serde_json::to_writer_pretty(f, self).context("sérialisation de l'état")?;
        Ok(())
    }
}

impl<T: DeserializeOwned, R: DeserializeOwned> EtatScan<T, R> {
    /// Recharge un état depuis `fichier`.
    pub fn charger(fichier: &Path) -> anyhow::Result<Self> {
        let f = std::fs::File::open(fichier)
            .with_context(|| format!("ouverture de {}", fichier.display()))?;
        serde_json::from_reader(f).context("état JSON invalide")
    }
}

/// Date/heure courante formatée pour les en-têtes et états.
pub fn maintenant() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Date/heure format d'affichage des fichiers de sortie (JJ/MM/AAAA HH:MM:SS).
pub fn maintenant_humain() -> String {
    chrono::Local::now().format("%d/%m/%Y %H:%M:%S").to_string()
}
