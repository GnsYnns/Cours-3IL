//! Écriture des fichiers de sortie texte lisibles.

use std::io::Write;
use std::path::Path;

/// Écrit (ou ajoute) un bloc de lignes dans `fichier`.
/// Chaque élément de `lignes` devient une ligne ; un saut de ligne
/// final sépare les blocs en mode append.
pub fn ecrire_sortie<I, S>(fichier: &Path, append: bool, lignes: I) -> std::io::Result<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let f = std::fs::OpenOptions::new()
        .create(true)
        .append(append)
        .truncate(!append)
        .write(true)
        .open(fichier)?;
    let mut w = std::io::BufWriter::new(f);
    for l in lignes {
        writeln!(w, "{}", l.as_ref())?;
    }
    writeln!(w)?;
    w.flush()
}

/// Charge une liste de mots depuis un fichier amont.
///
/// Accepte un document JSON `{"mots":[…]}` (sortie `wordlist_web` /
/// `wordlist_profil`, port `mots`) ou un texte brut un-mot-par-ligne.
pub fn mots_depuis_fichier(fichier: &Path) -> anyhow::Result<Vec<String>> {
    let contenu = std::fs::read_to_string(fichier)
        .map_err(|e| anyhow::anyhow!("liste illisible {} : {e}", fichier.display()))?;
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&contenu)
        && let Some(mots) = v.get("mots").and_then(|m| m.as_array())
    {
        return Ok(mots
            .iter()
            .filter_map(|m| m.as_str().map(String::from))
            .collect());
    }
    Ok(contenu
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect())
}
