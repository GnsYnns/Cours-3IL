//! Coloration syntaxique JSON minimaliste (sans dépendance).
//!
//! Tokenise une chaîne JSON en segments `(classe_css, texte)` :
//! `"jk"` clé, `"js"` chaîne, `"jn"` nombre, `"jl"` littéral
//! (true/false/null), `"jp"` ponctuation, `""` le reste (blancs).

/// Découpe `src` en segments colorables. Le texte total concaténé est
/// identique à `src` (aucun caractère perdu).
pub fn highlight_json(src: &str) -> Vec<(&'static str, String)> {
    let b = src.as_bytes();
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut i = 0;
    let mut debut: usize = 0; // début du segment « neutre » en cours

    macro_rules! flush {
        ($j:expr) => {
            if debut < $j {
                out.push(("", src[debut..$j].to_string()));
            }
        };
    }

    while i < b.len() {
        match b[i] {
            b'"' => {
                flush!(i);
                // Fin de la chaîne (en tenant compte des échappements).
                let mut j = i + 1;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                let fin = (j + 1).min(b.len());
                // Clé si le prochain non-blanc est ':'
                let mut k = fin;
                while k < b.len() && b[k].is_ascii_whitespace() {
                    k += 1;
                }
                let cls = if k < b.len() && b[k] == b':' {
                    "jk"
                } else {
                    "js"
                };
                out.push((cls, src[i..fin].to_string()));
                i = fin;
                debut = i;
            }
            b'-' | b'0'..=b'9' => {
                flush!(i);
                let mut j = i + 1;
                while j < b.len() && matches!(b[j], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    j += 1;
                }
                out.push(("jn", src[i..j].to_string()));
                i = j;
                debut = i;
            }
            b'{' | b'}' | b'[' | b']' | b':' | b',' => {
                flush!(i);
                out.push(("jp", src[i..i + 1].to_string()));
                i += 1;
                debut = i;
            }
            _ => {
                // Littéral ? true / false / null ; sinon caractère neutre.
                let lit = ["true", "false", "null"]
                    .iter()
                    .find(|lit| src[i..].starts_with(*lit));
                if let Some(lit) = lit {
                    flush!(i);
                    let j = i + lit.len();
                    out.push(("jl", src[i..j].to_string()));
                    i = j;
                    debut = i;
                } else {
                    i += 1;
                }
            }
        }
    }
    flush!(b.len());
    out
}
