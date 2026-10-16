//! Helpers réseau : expansion CIDR, validation IP.

use anyhow::{Context, bail};

/// Développe un CIDR en liste d'IP hôtes (chaînes).
/// Pour un /31 ou /32 (pas d'hôtes adressables), renvoie le réseau lui-même.
pub fn hotes_cidr(cidr: &str) -> anyhow::Result<Vec<String>> {
    let net: ipnet::IpNet = cidr
        .parse()
        .with_context(|| format!("CIDR invalide : {cidr}"))?;
    let hotes: Vec<String> = net.hosts().map(|h| h.to_string()).collect();
    if !hotes.is_empty() {
        return Ok(hotes);
    }
    // /32, /128 : on scanne l'adresse réseau elle-même
    Ok(vec![net.network().to_string()])
}

/// Vrai si `s` est une adresse IP (v4 ou v6) valide.
pub fn ip_valide(s: &str) -> bool {
    s.parse::<std::net::IpAddr>().is_ok()
}

/// Valide `s` comme IP et la renvoie normalisée.
pub fn ip(s: &str) -> anyhow::Result<String> {
    s.parse::<std::net::IpAddr>()
        .map(|a| a.to_string())
        .with_context(|| format!("IP invalide : {s}"))
}

/// Développe une liste de cibles mixtes : IP seules ou CIDR.
pub fn cibles_mixtes(specs: &[String]) -> anyhow::Result<Vec<String>> {
    let mut out = Vec::new();
    for s in specs {
        if s.contains('/') {
            out.extend(hotes_cidr(s)?);
        } else if ip_valide(s) {
            out.push(s.clone());
        } else {
            bail!("cible invalide : {s} (ni IP ni CIDR)");
        }
    }
    Ok(out)
}

/// Niveaux de vitesse communs aux trois outils.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vitesse {
    Lent,
    Moyen,
    Rapide,
}

impl Vitesse {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "lent" => Some(Self::Lent),
            "moyen" => Some(Self::Moyen),
            "rapide" => Some(Self::Rapide),
            _ => None,
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Lent => "lent",
            Self::Moyen => "moyen",
            Self::Rapide => "rapide",
        }
    }

    pub const CHOIX: &'static [&'static str] = &["lent", "moyen", "rapide"];
}
