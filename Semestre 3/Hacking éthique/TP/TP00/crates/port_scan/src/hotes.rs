//! Construction de la liste des hôtes : IP, CIDR, fichier texte ou JSON
//! de sortie de ping_sweep.

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tp_common::net;
use tp_proto::{Hote, SweepFile};

/// Une tâche de scan = (ip, nom d'hôte, port).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tache {
    pub ip: String,
    pub nom: String,
    pub port: u16,
}

/// Lit les IP (et noms) d'un fichier texte de sortie ping_sweep :
/// lignes `IP | nom | latence | ttl | os` (lignes `#` ignorées).
pub fn lire_hotes_fichier(fichier: &Path) -> anyhow::Result<Vec<Hote>> {
    let contenu = std::fs::read_to_string(fichier)
        .with_context(|| format!("lecture de {}", fichier.display()))?;
    let mut hotes = Vec::new();
    for ligne in contenu.lines() {
        let l = ligne.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let champs: Vec<&str> = l.split('|').map(|c| c.trim()).collect();
        if !net::ip_valide(champs[0]) {
            continue;
        }
        let nom = champs
            .get(1)
            .filter(|n| **n != "-" && !n.is_empty())
            .map(|n| n.to_string())
            .unwrap_or_default();
        hotes.push(Hote {
            ip: champs[0].to_string(),
            nom,
            latence_ms: None,
            ttl: None,
            os: String::new(),
        });
    }
    Ok(hotes)
}

/// Lit les hôtes d'un fichier JSON produit par ping_sweep (`--hotes-json`).
/// Tolère aussi un document `foreach` (`{"item": <hôte|[hôtes]>}`) : un item
/// issu d'un tableau `hotes` devient un scan à un seul hôte.
pub fn lire_hotes_json(fichier: &Path) -> anyhow::Result<Vec<Hote>> {
    let brut = std::fs::read_to_string(fichier)
        .with_context(|| format!("lecture de {}", fichier.display()))?;
    let v: serde_json::Value = serde_json::from_str(&brut)
        .with_context(|| format!("JSON invalide dans {}", fichier.display()))?;
    if let Ok(sf) = serde_json::from_value::<SweepFile>(v.clone()) {
        return Ok(sf.hotes);
    }
    let item = v.get("item").cloned().unwrap_or(v);
    if let Ok(h) = serde_json::from_value::<Hote>(item.clone()) {
        return Ok(vec![h]);
    }
    if let Ok(hs) = serde_json::from_value::<Vec<Hote>>(item) {
        return Ok(hs);
    }
    bail!("format d'hôtes non reconnu dans {}", fichier.display());
}

/// Déduplique des hôtes par IP en conservant l'ordre.
pub fn dedup(hotes: Vec<Hote>) -> Vec<Hote> {
    let mut vus = std::collections::HashSet::new();
    hotes
        .into_iter()
        .filter(|h| vus.insert(h.ip.clone()))
        .collect()
}

/// Construit la liste des hôtes selon la source choisie en CLI.
pub fn construire_hotes(
    ip: &Option<String>,
    subnet: &[String],
    hotes_txt: &Option<String>,
    hotes_json: &Option<String>,
) -> anyhow::Result<(Vec<Hote>, String)> {
    if let Some(ip) = ip {
        let ip = net::ip(ip)?;
        return Ok((
            vec![Hote {
                ip: ip.clone(),
                nom: String::new(),
                latence_ms: None,
                ttl: None,
                os: String::new(),
            }],
            format!("IP {ip}"),
        ));
    }
    if let Some(f) = hotes_json {
        let hotes = dedup(lire_hotes_json(Path::new(f))?);
        if hotes.is_empty() {
            bail!("aucune IP valide dans '{f}'");
        }
        let n = hotes.len();
        return Ok((hotes, format!("fichier JSON {f} ({n} hôte(s))")));
    }
    if let Some(f) = hotes_txt {
        let hotes = dedup(lire_hotes_fichier(Path::new(f))?);
        if hotes.is_empty() {
            bail!("aucune IP valide dans '{f}'");
        }
        let n = hotes.len();
        return Ok((hotes, format!("fichier {f} ({n} hôte(s))")));
    }
    if !subnet.is_empty() {
        let mut hotes = Vec::new();
        let mut desc = Vec::new();
        for cidr in subnet {
            for ip in net::hotes_cidr(cidr)? {
                hotes.push(Hote {
                    ip,
                    nom: String::new(),
                    latence_ms: None,
                    ttl: None,
                    os: String::new(),
                });
            }
            desc.push(cidr.clone());
        }
        return Ok((hotes, desc.join(", ")));
    }
    bail!("précisez une cible : --ip, --subnet, --hotes ou --hotes-json")
}

/// Produit le produit cartésien hôtes × ports.
pub fn construire_taches(hotes: &[Hote], ports: &[u16]) -> Vec<Tache> {
    let mut taches = Vec::with_capacity(hotes.len() * ports.len());
    for h in hotes {
        for &p in ports {
            taches.push(Tache {
                ip: h.ip.clone(),
                nom: h.nom.clone(),
                port: p,
            });
        }
    }
    taches
}
