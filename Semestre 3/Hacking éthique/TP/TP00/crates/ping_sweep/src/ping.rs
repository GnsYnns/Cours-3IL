//! Ping ICMP via la commande système, estimation d'OS, DNS inverse.

use std::net::IpAddr;
use std::process::Command;
use std::time::{Duration, Instant};
use tp_proto::Hote;

/// Estimation de l'OS d'après le TTL observé (comme TP01 Python).
pub fn deviner_os(ttl: Option<u32>) -> String {
    match ttl {
        None => "inconnu".into(),
        Some(t) if t <= 64 => "Linux/Unix".into(),
        Some(t) if t <= 128 => "Windows".into(),
        Some(_) => "Equipement reseau".into(),
    }
}

/// Extrait le TTL de la sortie de la commande ping (`ttl=64` / `TTL=128`).
pub fn extraire_ttl(sortie: &[u8]) -> Option<u32> {
    let s = String::from_utf8_lossy(sortie).to_lowercase();
    let pos = s.find("ttl=")? + 4;
    let fin = s[pos..]
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(s.len() - pos);
    s[pos..pos + fin].parse().ok()
}

/// Ping une IP via la commande système `ping`.
/// `Some(Hote)` si l'hôte répond, `None` sinon.
pub fn ping(ip: &str, timeout: Duration) -> Option<Hote> {
    let secs = timeout.as_secs().max(1);
    #[cfg(windows)]
    let cmd = Command::new("ping")
        .args(["-n", "1", "-w", &(secs * 1000).to_string(), ip])
        .output();
    #[cfg(not(windows))]
    let cmd = Command::new("ping")
        .args(["-c", "1", "-W", &secs.to_string(), ip])
        .output();
    let t0 = Instant::now();
    let proc = cmd.ok()?;
    let latence_ms = (t0.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
    if !proc.status.success() {
        return None;
    }
    let ttl = extraire_ttl(&proc.stdout);
    Some(Hote {
        ip: ip.to_string(),
        nom: String::new(),
        latence_ms: Some(latence_ms),
        ttl,
        os: deviner_os(ttl),
    })
}

/// Résolution DNS inverse d'une IP (sans blocage long : le resolver
/// système gère ses propres timeouts).
pub fn resoudre_nom(ip: &str) -> String {
    let addr: IpAddr = match ip.parse() {
        Ok(a) => a,
        Err(_) => return "-".into(),
    };
    dns_lookup::lookup_addr(&addr).unwrap_or_else(|_| "-".into())
}

/// Résout les noms de tous les hôtes en parallèle (≤ 50 threads).
pub fn resoudre_noms(hotes: &mut [Hote]) {
    let nb = hotes.len().clamp(1, 50);
    let chunk = hotes.len().div_ceil(nb);
    std::thread::scope(|s| {
        for morceau in hotes.chunks_mut(chunk) {
            s.spawn(move || {
                for h in morceau.iter_mut() {
                    if h.nom.is_empty() {
                        h.nom = resoudre_nom(&h.ip);
                    }
                }
            });
        }
    });
}
