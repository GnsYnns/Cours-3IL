//! Prédicats JSON partagés entre les nœuds `filtre` et `condition`.
//!
//! `extraire_champ` résout un chemin pointé (`a.b.0.c`, vide = racine) et
//! `eval_pred` applique un opérateur de comparaison.

use serde_json::Value;

/// Résout un chemin pointé dans une valeur JSON.
/// Segments numériques indexent les tableaux, les autres les objets.
pub fn extraire_champ<'a>(v: &'a Value, chemin: &str) -> Option<&'a Value> {
    let mut cur = v;
    for seg in chemin.split('.').filter(|s| !s.is_empty()) {
        cur = match cur {
            Value::Object(m) => m.get(seg)?,
            Value::Array(a) => a.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(cur)
}

/// Convertit une valeur JSON en chaîne comparable.
fn texte(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Compare deux valeurs comme nombres si possible.
fn cmp_num(a: &Value, b: &str) -> Option<std::cmp::Ordering> {
    let fa = a.as_f64().or_else(|| a.as_str()?.trim().parse().ok())?;
    let fb: f64 = b.trim().parse().ok()?;
    fa.partial_cmp(&fb)
}

/// Évalue `v op valeur`.
/// Ops : `existe`, `egal`, `different`, `contient`, `superieur`,
/// `inferieur`, `regex`. Op inconnu ou `v` absent → `false`
/// (`different` renvoie vrai quand le champ n'existe pas).
pub fn eval_pred(v: Option<&Value>, op: &str, valeur: &str) -> bool {
    let Some(v) = v else {
        return op == "different";
    };
    match op {
        "existe" => true,
        "egal" => match v {
            Value::Number(n) => n
                .as_f64()
                .is_some_and(|f| valeur.trim().parse::<f64>().is_ok_and(|x| f == x)),
            Value::Bool(b) => valeur.trim() == b.to_string(),
            _ => texte(v) == valeur,
        },
        "different" => !eval_pred(Some(v), "egal", valeur),
        "contient" => match v {
            Value::String(s) => s.contains(valeur),
            Value::Array(a) => a.iter().any(|e| texte(e).contains(valeur)),
            Value::Object(m) => m.contains_key(valeur),
            _ => false,
        },
        "superieur" => match v {
            Value::Array(a) => {
                cmp_num(&Value::from(a.len() as u64), valeur).is_some_and(|o| o.is_gt())
            }
            _ => cmp_num(v, valeur).is_some_and(|o| o.is_gt()),
        },
        "inferieur" => match v {
            Value::Array(a) => {
                cmp_num(&Value::from(a.len() as u64), valeur).is_some_and(|o| o.is_lt())
            }
            _ => cmp_num(v, valeur).is_some_and(|o| o.is_lt()),
        },
        "regex" => regex::Regex::new(valeur).is_ok_and(|re| re.is_match(&texte(v))),
        _ => false,
    }
}

/// Filtre les éléments d'un document JSON selon un prédicat.
///
/// `champ` sélectionne le tableau à filtrer :
/// - `a.b[].c` : tableau `a.b`, prédicat évalué sur le sous-champ `c`
///   de chaque élément (`a.b[]` = élément entier) ;
/// - `a.b` : si c'est un tableau → prédicat sur chaque élément ;
///   sinon → document gardé tel quel si le prédicat passe ;
/// - `` ou `[]` : racine.
///
/// Renvoie les éléments conservés (tableau, vide si rien ne passe ou
/// chemin invalide).
pub fn filtrer(v: &Value, champ: &str, op: &str, valeur: &str) -> Vec<Value> {
    if let Some((avant, apres)) = champ.split_once("[]") {
        let arr = extraire_champ(v, avant.trim_end_matches('.'));
        let sous = apres.trim_start_matches('.');
        if let Some(Value::Array(items)) = arr {
            return items
                .iter()
                .filter(|e| {
                    let cible = if sous.is_empty() {
                        Some(*e)
                    } else {
                        extraire_champ(e, sous)
                    };
                    eval_pred(cible, op, valeur)
                })
                .cloned()
                .collect();
        }
        return Vec::new();
    }
    match extraire_champ(v, champ) {
        Some(Value::Array(items)) => items
            .iter()
            .filter(|e| eval_pred(Some(e), op, valeur))
            .cloned()
            .collect(),
        Some(x) if eval_pred(Some(x), op, valeur) => vec![x.clone()],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extraire_chemin_pointe() {
        let v = json!({"a": {"b": [{"c": 42}]}});
        assert_eq!(extraire_champ(&v, "a.b.0.c"), Some(&json!(42)));
        assert_eq!(extraire_champ(&v, "a.b.1.c"), None);
        assert_eq!(extraire_champ(&v, ""), Some(&v));
        assert_eq!(extraire_champ(&v, "a.zz"), None);
    }

    #[test]
    fn pred_egal_different() {
        let s = json!("80");
        let n = json!(80);
        assert!(eval_pred(Some(&s), "egal", "80"));
        assert!(eval_pred(Some(&n), "egal", "80"));
        assert!(eval_pred(Some(&n), "different", "443"));
        assert!(eval_pred(None, "different", "443"));
        assert!(!eval_pred(None, "egal", "443"));
        assert!(eval_pred(Some(&json!(true)), "egal", "true"));
    }

    #[test]
    fn pred_contient() {
        assert!(eval_pred(Some(&json!("admin.php")), "contient", "php"));
        assert!(eval_pred(
            Some(&json!([80, 443, "8080"])),
            "contient",
            "443"
        ));
        assert!(eval_pred(
            Some(&json!({"host": "x", "open": true})),
            "contient",
            "host"
        ));
    }

    #[test]
    fn pred_ordre_regex() {
        assert!(eval_pred(Some(&json!(443)), "superieur", "80"));
        assert!(eval_pred(Some(&json!("22")), "inferieur", "80"));
        assert!(!eval_pred(Some(&json!(80)), "superieur", "80"));
        assert!(eval_pred(
            Some(&json!("test.example.com")),
            "regex",
            r"\.example\.com$"
        ));
        assert!(!eval_pred(Some(&json!("x")), "regex", "("));
        assert!(!eval_pred(Some(&json!("x")), "op_inconnu", "y"));
    }

    #[test]
    fn pred_sur_tableaux() {
        let a = json!([1, 2, 3]);
        assert!(eval_pred(Some(&a), "superieur", "0"));
        assert!(eval_pred(Some(&a), "superieur", "2"));
        assert!(!eval_pred(Some(&a), "inferieur", "3"));
    }

    #[test]
    fn filtrer_tableau_simple() {
        let v = json!({"ports": [{"port": 22}, {"port": 80}, {"port": 443}]});
        // champ[]sous-champ : garde les ports > 80.
        let r = filtrer(&v, "ports[].port", "superieur", "80");
        assert_eq!(r, vec![json!({"port": 443})]);
        // Élément entier : « contient » sur un objet = présence de la clé.
        let r2 = filtrer(&v, "ports[]", "contient", "port");
        assert_eq!(r2.len(), 3);
        assert!(filtrer(&v, "ports[]", "contient", "service").is_empty());
    }

    #[test]
    fn filtrer_racine_et_scalaire() {
        let v = json!({"a": {"b": [10, 20, 30]}});
        assert_eq!(
            filtrer(&v, "a.b", "superieur", "15"),
            vec![json!(20), json!(30)]
        );
        let s = json!({"nom": "web"});
        assert_eq!(filtrer(&s, "nom", "egal", "web"), vec![json!("web")]);
        assert!(filtrer(&s, "nom", "egal", "db").is_empty());
        assert!(filtrer(&s, "inexistant", "egal", "x").is_empty());
    }
}
