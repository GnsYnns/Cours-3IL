//! wordlist_profil — candidats mots de passe par profil (inspiré CUPP).
//!
//! Combine les mots du profil (prénom, nom, surnom, animal, ville…)
//! avec des dates, des années, des suffixes numériques et des variantes
//! leet/capitalisation. Ordre : candidats les plus probables d'abord.

use std::collections::HashSet;
use tp_proto::WordlistFile;

/// Variante leet : a→4 e→3 i→1 o→0 s→5 t→7 (l→1, g→9).
pub fn leet(mot: &str) -> String {
    mot.chars()
        .map(|c| match c.to_ascii_lowercase() {
            'a' => '4',
            'e' => '3',
            'i' | 'l' => '1',
            'o' => '0',
            's' => '5',
            't' => '7',
            'g' => '9',
            c => c,
        })
        .collect()
}

/// Première lettre en majuscule (`admin` → `Admin`).
pub fn capitalize(mot: &str) -> String {
    let mut c = mot.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Suffixes dérivés d'une date `jjmmaaaa` ou `aaaa` :
/// `12041990` → ["12041990","1990","1204"], `1990` → ["1990"].
pub fn variantes_date(date: &str) -> Vec<String> {
    let d: String = date.chars().filter(|c| c.is_ascii_digit()).collect();
    if d.len() == 8 {
        vec![d.clone(), d[4..].to_string(), d[..4].to_string()]
    } else if d.len() == 4 {
        vec![d]
    } else {
        Vec::new()
    }
}

/// Parse une plage `aaaa-aaaa` (borne à ±200 ans pour la sécurité).
pub fn plage_annees(s: &str) -> Vec<String> {
    let Some((a, b)) = s.trim().split_once('-') else {
        return Vec::new();
    };
    let (Ok(a), Ok(b)) = (a.trim().parse::<u32>(), b.trim().parse::<u32>()) else {
        return Vec::new();
    };
    let (lo, hi) = (a.min(b), a.max(b).min(a.min(b) + 200));
    (lo..=hi).map(|y| y.to_string()).collect()
}

/// Génère les candidats : bases (brut + Capitalize), puis suffixes
/// dates → années → numériques, puis variantes leet, concat de paires.
pub fn generer(
    mots: &[String],
    dates: &[String],
    annees: &[String],
    nums: u32,
    leet_on: bool,
    max: usize,
) -> Vec<String> {
    let mut vus = HashSet::new();
    let mut out = Vec::new();
    let push = |s: String, vus: &mut HashSet<String>, out: &mut Vec<String>| {
        if out.len() < max && !s.is_empty() && vus.insert(s.clone()) {
            out.push(s);
        }
    };

    // Suffixes (ordre : dates, années, numériques).
    let mut suffixes: Vec<String> = dates.iter().flat_map(|d| variantes_date(d)).collect();
    suffixes.extend(annees.iter().cloned());
    suffixes.extend((0..=nums).map(|n| n.to_string()));
    let mut vus_s = HashSet::new();
    suffixes.retain(|s| vus_s.insert(s.clone()));

    // Bases : brut + Capitalize (les plus probables d'abord).
    let mut bases: Vec<String> = Vec::new();
    for m in mots {
        let m = m.trim().to_lowercase();
        if !m.is_empty() {
            bases.push(m.clone());
            bases.push(capitalize(&m));
        }
    }
    // Formes leet des mots bruts (après les bases classiques).
    if leet_on {
        for m in mots {
            let l = leet(&m.trim().to_lowercase());
            if !l.is_empty() {
                bases.push(l);
            }
        }
    }

    for b in &bases {
        push(b.clone(), &mut vus, &mut out);
        for s in &suffixes {
            push(format!("{b}{s}"), &mut vus, &mut out);
            if out.len() >= max {
                return out;
            }
        }
    }

    // Concat de paires de mots bruts.
    let bruts: Vec<String> = mots
        .iter()
        .map(|m| m.trim().to_lowercase())
        .filter(|m| !m.is_empty())
        .collect();
    for i in 0..bruts.len() {
        for j in 0..bruts.len() {
            if i != j {
                push(format!("{}{}", bruts[i], bruts[j]), &mut vus, &mut out);
                if out.len() >= max {
                    return out;
                }
            }
        }
    }
    out
}

/// Document JSON de sortie (port `wordlist`).
pub fn wordlist_file(source: &str, mots: Vec<String>) -> WordlistFile {
    WordlistFile {
        tool: "wordlist_profil".into(),
        date: tp_common::etat::maintenant(),
        source: source.to_string(),
        mots,
        emails: Vec::new(),
    }
}

/// Sortie texte : un mot par ligne.
pub fn lignes_sortie(mots: &[String]) -> Vec<String> {
    mots.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leet_substitue() {
        assert_eq!(leet("admin"), "4dm1n");
        assert_eq!(leet("password"), "p455w0rd");
        assert_eq!(leet("xyz"), "xyz");
    }

    #[test]
    fn dates_variantes() {
        assert_eq!(variantes_date("12041990"), vec!["12041990", "1990", "1204"]);
        assert_eq!(variantes_date("1990"), vec!["1990"]);
        assert!(variantes_date("abc").is_empty());
    }

    #[test]
    fn plage_bornee() {
        assert_eq!(plage_annees("1990-1992"), vec!["1990", "1991", "1992"]);
        assert!(plage_annees("abc").is_empty());
        assert_eq!(plage_annees("1990-1990"), vec!["1990"]);
    }

    #[test]
    fn genere_ordre_et_dedup() {
        let m = generer(
            &["admin".into(), "lounge".into()],
            &["12041990".into()],
            &["2024".into()],
            2,
            true,
            20000,
        );
        assert_eq!(m[0], "admin");
        assert!(m.contains(&"Admin".to_string()));
        assert!(m.contains(&"admin12041990".to_string()));
        assert!(m.contains(&"admin2024".to_string()));
        assert!(m.contains(&"admin0".to_string()));
        assert!(m.contains(&"4dm1n".to_string()));
        assert!(m.contains(&"adminlounge".to_string()));
        // Dédup : un seul "admin".
        assert_eq!(m.iter().filter(|x| *x == "admin").count(), 1);
    }

    #[test]
    fn cap_max() {
        let m = generer(&["a".into(), "b".into()], &[], &[], 99, false, 10);
        assert_eq!(m.len(), 10);
    }
}
