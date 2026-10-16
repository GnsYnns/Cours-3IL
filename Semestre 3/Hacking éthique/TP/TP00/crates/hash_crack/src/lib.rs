//! hash_crack : cassage de hash par dictionnaire (md5, sha1, sha256).
//!
//! Pour chaque hash cible, chaque mot de la wordlist est haché puis comparé.
//! La parallélisation se fait sur des tranches de wordlist via
//! `tp_common::run_scan`.

use anyhow::{Context, bail};
use md5::Md5;
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tp_common::{Controle, Emitter, ScanConfig, ScanOutcome, run_scan};
use tp_proto::ToolEvent;

/// Algorithme de hash supporté.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algo {
    Md5,
    Sha1,
    Sha256,
}

impl Algo {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "md5" => Some(Self::Md5),
            "sha1" => Some(Self::Sha1),
            "sha256" => Some(Self::Sha256),
            _ => None,
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
        }
    }

    /// Longueur attendue d'un empreinte hexadécimale.
    pub fn taille_hex(self) -> usize {
        match self {
            Self::Md5 => 32,
            Self::Sha1 => 40,
            Self::Sha256 => 64,
        }
    }

    /// Empreinte hexadécimale (minuscules) de `clair`.
    pub fn digest(self, clair: &str) -> String {
        match self {
            Self::Md5 => format!("{:x}", Md5::digest(clair.as_bytes())),
            Self::Sha1 => format!("{:x}", Sha1::digest(clair.as_bytes())),
            Self::Sha256 => format!("{:x}", Sha256::digest(clair.as_bytes())),
        }
    }
}

/// Un hash cassé.
#[derive(Clone, Debug)]
pub struct CrackHit {
    pub hash: String,
    pub clair: String,
}

/// Résultat par hash cible dans le fichier de sortie.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrackResultat {
    pub hash: String,
    pub algo: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub clair: Option<String>,
    pub trouve: bool,
}

/// Fichier JSON de sortie.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrackFile {
    pub tool: String,
    pub date: String,
    pub algo: String,
    pub resultats: Vec<CrackResultat>,
    pub essais: u64,
}

/// Extrait les hash cibles d'un fichier JSON souple : tableau de
/// chaînes, ou objets ayant un champ `hash` (n'importe où dans le doc).
pub fn hashs_depuis_json(path: &Path) -> anyhow::Result<Vec<String>> {
    let v: serde_json::Value = tp_proto::lire_json(path)?;
    let mut out = Vec::new();
    fn rec(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|e| rec(e, out)),
            serde_json::Value::Object(m) => {
                if let Some(serde_json::Value::String(h)) = m.get("hash") {
                    out.push(h.clone());
                } else {
                    m.values().for_each(|e| rec(e, out));
                }
            }
            _ => {}
        }
    }
    rec(&v, &mut out);
    Ok(out)
}

/// Normalise et valide une liste d'empreintes hexadécimales.
pub fn normaliser_hashs(hashs: &[String], algo: Algo) -> anyhow::Result<Vec<String>> {
    let mut out = Vec::new();
    for h in hashs {
        let h = h.trim().to_lowercase();
        if h.is_empty() {
            continue;
        }
        if h.len() != algo.taille_hex() || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            bail!("hash '{h}' : pas une empreinte {} valide", algo.nom());
        }
        out.push(h);
    }
    if out.is_empty() {
        bail!("aucun hash à casser");
    }
    Ok(out)
}

/// Taille d'une tranche de wordlist par tâche.
const CHUNK: usize = 512;

/// Découpe la wordlist en tâches indices de tranches.
pub fn taches_crack(nb_mots: usize) -> Vec<usize> {
    (0..nb_mots.div_ceil(CHUNK)).collect()
}

/// Paramètres d'exécution.
pub struct Params {
    pub algo: Algo,
    pub hashs: Vec<String>,
    pub mots: Arc<Vec<String>>,
    pub desc: String,
    pub threads: usize,
    pub delai: Duration,
    pub timeout: Duration,
}

/// Lance le cassage : événements `Start`/`Hit`/`Done`, renvoie les hits.
pub fn executer(
    p: Params,
    controle: &Controle,
    events: &Emitter,
) -> anyhow::Result<ScanOutcome<usize, CrackHit>> {
    let total_taches = p.mots.len().div_ceil(CHUNK) as u64;
    events.emit(&ToolEvent::Start {
        tool: "hash_crack".into(),
        total: total_taches,
        desc: p.desc.clone(),
    });
    let cibles: Arc<HashSet<String>> = Arc::new(p.hashs.iter().cloned().collect());
    let mots = p.mots.clone();
    let algo = p.algo;
    let cfg = ScanConfig {
        tool: "hash_crack".into(),
        found_label: "cassés".into(),
        threads: p.threads,
        timeout: p.timeout,
        delai: p.delai,
    };
    let out = run_scan(
        taches_crack(p.mots.len()),
        &cfg,
        controle,
        events,
        move |&i, _cfg| {
            let debut = i * CHUNK;
            let fin = (debut + CHUNK).min(mots.len());
            let hits: Vec<CrackHit> = mots[debut..fin]
                .iter()
                .filter_map(|m| {
                    let d = algo.digest(m);
                    cibles.contains(&d).then(|| CrackHit {
                        hash: d,
                        clair: m.clone(),
                    })
                })
                .collect();
            (!hits.is_empty()).then_some(hits)
        },
        |_| {},
    );
    // run_scan ne conserve qu'un R par tâche : ici R = Vec<CrackHit>.
    // On aplatit en ré-émettant un Hit par cassage.
    let mut aplatis = Vec::new();
    for hits in out.resultats {
        for h in hits {
            events.emit(&ToolEvent::Hit {
                data: serde_json::json!({"hash": h.hash, "clair": h.clair}),
            });
            events.hit(&format!("[+] {} = {}", h.hash, h.clair));
            aplatis.push(h);
        }
    }
    Ok(ScanOutcome {
        resultats: aplatis,
        scannes: out.scannes * CHUNK as u64,
        restantes: out.restantes,
        interrompu: out.interrompu,
        duree: out.duree,
    })
}

/// Construit le document de sortie : une entrée par hash cible.
pub fn crack_file(algo: Algo, hashs: &[String], hits: &[CrackHit], essais: u64) -> CrackFile {
    let resultats = hashs
        .iter()
        .map(|h| {
            let clair = hits.iter().find(|x| &x.hash == h).map(|x| x.clair.clone());
            CrackResultat {
                hash: h.clone(),
                algo: algo.nom().into(),
                trouve: clair.is_some(),
                clair,
            }
        })
        .collect();
    CrackFile {
        tool: "hash_crack".into(),
        date: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        algo: algo.nom().into(),
        resultats,
        essais,
    }
}

/// Charge une wordlist (une ligne = un mot, lignes vides ignorées).
pub fn charger_wordlist(path: &Path) -> anyhow::Result<Vec<String>> {
    let contenu = std::fs::read_to_string(path)
        .with_context(|| format!("wordlist introuvable : {}", path.display()))?;
    Ok(contenu
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn algo_parse_et_digest() {
        assert_eq!(Algo::parse("md5"), Some(Algo::Md5));
        assert_eq!(Algo::parse("SHA256"), None); // sensible à la casse
        // md5("password") et sha1("password") = valeurs connues.
        assert_eq!(
            Algo::Md5.digest("password"),
            "5f4dcc3b5aa765d61d8327deb882cf99"
        );
        assert_eq!(
            Algo::Sha256.digest("password"),
            "5e884898da28047151d0e56f8dc6292773603d0d6aabbdd62a11ef721d1542d8"
        );
    }

    #[test]
    fn normalise_les_hashs() {
        let v = vec!["  5F4DCC3B5AA765D61D8327DEB882CF99 ".to_string()];
        let hs = normaliser_hashs(&v, Algo::Md5).unwrap();
        assert_eq!(hs[0], "5f4dcc3b5aa765d61d8327deb882cf99");
        assert!(normaliser_hashs(&["abc".into()], Algo::Md5).is_err());
        assert!(normaliser_hashs(&[], Algo::Md5).is_err());
    }

    #[test]
    fn crack_trouve_le_mot() {
        let mots = Arc::new(vec![
            "123456".to_string(),
            "password".to_string(),
            "qwerty".to_string(),
        ]);
        let out = executer(
            Params {
                algo: Algo::Md5,
                hashs: vec!["5f4dcc3b5aa765d61d8327deb882cf99".into()],
                mots,
                desc: "t".into(),
                threads: 2,
                delai: Duration::ZERO,
                timeout: Duration::from_secs(1),
            },
            &Controle::new(),
            &Emitter::new(false),
        )
        .unwrap();
        assert_eq!(out.resultats.len(), 1);
        assert_eq!(out.resultats[0].clair, "password");

        let f = crack_file(
            Algo::Md5,
            &[
                "5f4dcc3b5aa765d61d8327deb882cf99".into(),
                "0cc175b9c0f1b6a831c399e269772661".into(), // md5("a")
            ],
            &out.resultats,
            out.scannes,
        );
        assert!(f.resultats[0].trouve);
        assert!(!f.resultats[1].trouve); // "a" pas dans la wordlist
    }
}
