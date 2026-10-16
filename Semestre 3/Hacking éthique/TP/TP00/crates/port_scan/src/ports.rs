//! Parsing de spécifications de ports, scan TCP et identification de service.

use anyhow::{Context, bail};
use std::io::Read;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
use tp_proto::PortOuvert;

/// Ports les plus couramment ouverts (comme TP02 Python).
pub const PORTS_COMMUNS: &[u16] = &[
    21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 443, 445, 465, 587, 993, 995, 1723, 3306,
    3389, 5432, 5900, 6379, 8080, 8443,
];

/// Catégories utilisables dans `--ports` : web, acces, bdd, mail, fichiers, dns.
pub fn categorie(nom: &str) -> Option<&'static [u16]> {
    Some(match nom {
        "web" => &[80, 443, 8000, 8008, 8080, 8081, 8443, 8888],
        "acces" => &[22, 23, 3389, 5900, 5985, 5986],
        "bdd" => &[1433, 1521, 3306, 5432, 6379, 9200, 27017],
        "mail" => &[25, 110, 143, 465, 587, 993, 995],
        "fichiers" => &[21, 111, 139, 445, 2049],
        "dns" => &[53],
        _ => return None,
    })
}

/// Noms de services usuels (remplace /etc/services, portable).
fn nom_service_table(port: u16) -> Option<&'static str> {
    Some(match port {
        20 | 21 => "ftp",
        22 => "ssh",
        23 => "telnet",
        25 | 465 | 587 => "smtp",
        53 => "domain",
        80 | 8000 | 8008 | 8080 | 8081 | 8088 | 8888 => "http",
        110 => "pop3",
        111 => "rpcbind",
        135 => "msrpc",
        139 | 445 => "netbios-ssn",
        143 => "imap",
        443 | 8443 => "https",
        993 => "imaps",
        995 => "pop3s",
        1433 => "mssql",
        1521 => "oracle",
        1723 => "pptp",
        2049 => "nfs",
        3306 => "mysql",
        3389 => "rdp",
        5432 => "postgresql",
        5900 => "vnc",
        5985 => "winrm",
        5986 => "winrm-https",
        6379 => "redis",
        8009 => "ajp13",
        8180 => "http-alt",
        9200 => "elasticsearch",
        27017 => "mongodb",
        902 | 913 => "vmware-auth",
        3260 => "iscsi",
        _ => return None,
    })
}

/// Identification du service : la bannière d'abord (la plus fiable),
/// puis la table interne des ports connus, sinon "inconnu".
pub fn service_probable(port: u16, banniere: &str) -> String {
    let b = banniere.to_lowercase();
    if banniere.starts_with("SSH-") {
        return "ssh".into();
    }
    if b.contains("rfb") {
        return "vnc".into();
    }
    if b.contains("vmware authentication") {
        return "vmware-auth".into();
    }
    if b.contains("ftp") {
        return "ftp".into();
    }
    if b.contains("smtp") || b.contains("esmtp") {
        return "smtp".into();
    }
    if b.starts_with("http/") {
        return "http".into();
    }
    nom_service_table(port).unwrap_or("inconnu").to_string()
}

/// Parse une spec de ports : 'commun', 'tous', catégories ('web',
/// 'acces', 'bdd', 'mail', 'fichiers', 'dns'), listes '22,80' et
/// plages '1-1024' (combinables : 'web,3306,9000-9100').
pub fn parser_ports(spec: &str) -> anyhow::Result<Vec<u16>> {
    if spec == "commun" {
        return Ok(PORTS_COMMUNS.to_vec());
    }
    if spec == "tous" {
        return Ok((1u16..=u16::MAX).collect());
    }
    let mut ports = std::collections::BTreeSet::new();
    for morceau in spec.split(',') {
        let m = morceau.trim().to_lowercase();
        if m.is_empty() {
            continue;
        }
        if let Some(cat) = categorie(&m) {
            ports.extend(cat.iter().copied());
        } else if m == "commun" {
            ports.extend(PORTS_COMMUNS.iter().copied());
        } else if m == "tous" {
            ports.extend(1u16..=u16::MAX);
        } else if let Some((d, f)) = m.split_once('-') {
            let debut: u32 = d
                .trim()
                .parse()
                .with_context(|| format!("début de plage invalide : '{m}'"))?;
            let fin: u32 = f
                .trim()
                .parse()
                .with_context(|| format!("fin de plage invalide : '{m}'"))?;
            if debut > fin {
                bail!("plage inversée : '{m}'");
            }
            for p in debut..=fin {
                if p == 0 || p > 65535 {
                    bail!("port hors plage 1-65535 : {p}");
                }
                ports.insert(p as u16);
            }
        } else if let Ok(p) = m.parse::<u16>() {
            if p == 0 {
                bail!("port hors plage 1-65535 : 0");
            }
            ports.insert(p);
        } else {
            bail!(
                "'{m}' invalide (port, plage ou catégorie parmi : \
                 web, acces, bdd, mail, fichiers, dns)"
            );
        }
    }
    Ok(ports.into_iter().collect())
}

/// Tente de lire une bannière envoyée par le service (SSH, FTP…).
pub fn grab_banniere(sock: &TcpStream) -> String {
    let _ = sock.set_read_timeout(Some(Duration::from_millis(600)));
    let mut buf = [0u8; 256];
    match (&mut &*sock).read(&mut buf) {
        Ok(n) if n > 0 => String::from_utf8_lossy(&buf[..n])
            .trim()
            .chars()
            .take(60)
            .collect(),
        _ => String::new(),
    }
}

/// Scan d'un port TCP : connexion complète + bannière.
/// `Some(PortOuvert)` si ouvert, `None` sinon.
pub fn scan_port(ip: &str, port: u16, timeout: Duration) -> Option<PortOuvert> {
    let addr: SocketAddr = format!("{ip}:{port}").parse().ok()?;
    let t0 = Instant::now();
    let sock = TcpStream::connect_timeout(&addr, timeout).ok()?;
    let latence_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let banniere = grab_banniere(&sock);
    drop(sock);
    Some(PortOuvert {
        ip: ip.to_string(),
        port,
        service: service_probable(port, &banniere),
        latence_ms: Some((latence_ms * 100.0).round() / 100.0),
        banniere,
        nom: String::new(),
    })
}

/// Résout "hôte:port" (accepte un nom d'hôte) — utilisé pour les tests.
pub fn resoudre(hote_port: &str) -> Option<SocketAddr> {
    hote_port.to_socket_addrs().ok()?.next()
}
