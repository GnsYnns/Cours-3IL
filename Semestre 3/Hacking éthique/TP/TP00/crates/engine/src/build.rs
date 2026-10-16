//! Construction de la ligne de commande d'un nœud à partir de ses
//! paramètres et de ses entrées connectées.

use anyhow::{Context, bail};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tp_proto::model::{Node, NodeKind};

/// Valeur résolue d'une entrée de nœud.
#[derive(Clone, Debug)]
pub enum InputVal {
    /// Fichier JSON produit par le nœud amont (Hotes, Ports, Chemins).
    File(PathBuf),
    /// Valeur textuelle (sortie d'un nœud `variable`).
    Text(String),
}

fn param<'a>(node: &'a Node, nom: &str) -> Option<&'a str> {
    node.params
        .get(nom)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
}

/// Texte de la source `port` : entrée connectée (variable) ou paramètre.
fn texte<'a>(inputs: &'a HashMap<String, InputVal>, node: &'a Node, port: &str) -> Option<String> {
    match inputs.get(port) {
        Some(InputVal::Text(t)) => Some(t.clone()),
        Some(InputVal::File(_)) => None, // mauvais type : ignoré
        None => param(node, port).map(|s| s.to_string()),
    }
}

/// Ajoute --ip ou --subnet selon la nature de la cible.
fn arg_cible(argv: &mut Vec<String>, cible: &str) {
    if cible.parse::<std::net::IpAddr>().is_ok() {
        argv.extend(["--ip".into(), cible.to_string()]);
    } else {
        argv.extend(["--subnet".into(), cible.to_string()]);
    }
}

fn arg_commun(argv: &mut Vec<String>, node: &Node, out_txt: &Path, out_json: &Path) {
    if let Some(v) = param(node, "vitesse") {
        argv.extend(["--vitesse".into(), v.to_string()]);
    }
    if let Some(t) = param(node, "threads")
        && t != "0"
    {
        argv.extend(["--threads".into(), t.to_string()]);
    }
    argv.extend([
        "-o".into(),
        out_txt.display().to_string(),
        "--json".into(),
        out_json.display().to_string(),
        "--events".into(),
        "-".into(),
    ]);
}

/// Construit l'argv complet d'un nœud outil.
///
/// - `inputs` : port d'entrée → valeur résolue (fichier amont ou texte).
/// - `out_txt`/`out_json` : fichiers de sortie attribués au nœud.
pub fn build_argv(
    node: &Node,
    inputs: &HashMap<String, InputVal>,
    out_txt: &Path,
    out_json: &Path,
) -> anyhow::Result<Vec<String>> {
    let mut argv = Vec::new();
    match node.kind {
        NodeKind::PingSweep => {
            let cible = texte(inputs, node, "cible")
                .context("ping_sweep : aucune cible (entrée ou paramètre)")?;
            arg_cible(&mut argv, &cible);
            if param(node, "dns") == Some("false") {
                argv.push("--no-dns".into());
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::PortScan => {
            if let Some(InputVal::File(f)) = inputs.get("hotes") {
                argv.extend(["--hotes-json".into(), f.display().to_string()]);
            } else {
                let cible =
                    texte(inputs, node, "cible").context("port_scan : ni hôtes ni cible")?;
                arg_cible(&mut argv, &cible);
            }
            let ports = param(node, "ports").unwrap_or("commun");
            argv.extend(["--ports".into(), ports.to_string()]);
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::FuzzingHttp => {
            if let Some(InputVal::File(f)) = inputs.get("cibles") {
                argv.extend(["--cibles-json".into(), f.display().to_string()]);
            } else {
                let url = texte(inputs, node, "url").context("fuzzing_http : ni cibles ni url")?;
                argv.extend(["--url".into(), url]);
            }
            if let Some(InputVal::File(f)) = inputs.get("mots") {
                argv.extend(["--mots-json".into(), f.display().to_string()]);
            } else if let Some(w) = param(node, "wordlist") {
                argv.extend(["-w".into(), w.to_string()]);
            }
            if let Some(x) = param(node, "extensions") {
                argv.extend(["-x".into(), x.to_string()]);
            }
            if let Some(c) = param(node, "codes") {
                argv.extend(["-c".into(), c.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::Victime => {
            // shell_tp04 : pas de -o/--json/--events génériques.
            let mode = param(node, "mode").unwrap_or("bind");
            argv.extend(["--mode".into(), mode.to_string()]);
            if let Some(h) = param(node, "hote") {
                argv.extend(["--hote".into(), h.to_string()]);
            }
            if let Some(p) = param(node, "port") {
                argv.extend(["--port".into(), p.to_string()]);
            }
            if let Some(s) = param(node, "shell") {
                argv.extend(["--shell".into(), s.to_string()]);
            }
        }
        NodeKind::HashCrack => {
            if let Some(h) = texte(inputs, node, "hashes") {
                argv.extend(["--hash".into(), h]);
            } else {
                let h = param(node, "hashes")
                    .context("hash_crack : aucun hash (entrée ou paramètre)")?;
                argv.extend(["--hashes".into(), h.to_string()]);
            }
            let algo = param(node, "algo").unwrap_or("md5");
            argv.extend(["-a".into(), algo.to_string()]);
            if let Some(InputVal::File(f)) = inputs.get("mots") {
                argv.extend(["--mots-json".into(), f.display().to_string()]);
            } else if let Some(w) = param(node, "wordlist") {
                argv.extend(["-w".into(), w.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::DnsEnum => {
            let d = texte(inputs, node, "domaine")
                .context("dns_enum : aucun domaine (entrée ou paramètre)")?;
            argv.extend(["--domaine".into(), d]);
            if let Some(InputVal::File(f)) = inputs.get("mots") {
                argv.extend(["--mots-json".into(), f.display().to_string()]);
            } else if let Some(w) = param(node, "wordlist") {
                argv.extend(["-w".into(), w.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::BruteForce => {
            let c = texte(inputs, node, "cible")
                .context("brute_force : aucune cible (entrée ou paramètre)")?;
            argv.extend(["--cible".into(), c]);
            let s = param(node, "service").unwrap_or("ftp");
            argv.extend(["-s".into(), s.to_string()]);
            if let Some(p) = param(node, "port")
                && p != "0"
            {
                argv.extend(["--port".into(), p.to_string()]);
            }
            if let Some(u) = param(node, "users") {
                argv.extend(["-U".into(), u.to_string()]);
            }
            if let Some(InputVal::File(f)) = inputs.get("mots") {
                argv.extend(["--mots-json".into(), f.display().to_string()]);
            } else if let Some(m) = param(node, "passwords") {
                argv.extend(["-P".into(), m.to_string()]);
            }
            for (p, flag) in [
                ("chemin", "--chemin"),
                ("champ_user", "--champ-user"),
                ("champ_pass", "--champ-pass"),
                ("marqueur", "--marqueur"),
            ] {
                if let Some(v) = param(node, p) {
                    argv.extend([flag.into(), v.to_string()]);
                }
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::WebCrawler => {
            let url = texte(inputs, node, "url")
                .or_else(|| param(node, "url").map(str::to_string))
                .context("web_crawler : aucune url (entrée ou paramètre)")?;
            argv.extend(["--url".into(), url]);
            if let Some(p) = param(node, "profondeur") {
                argv.extend(["--profondeur".into(), p.to_string()]);
            }
            if let Some(m) = param(node, "max_pages") {
                argv.extend(["--max".into(), m.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::Fingerprint => {
            if let Some(InputVal::File(f)) = inputs.get("cibles") {
                argv.extend(["--cibles-json".into(), f.display().to_string()]);
            } else {
                let url = texte(inputs, node, "url")
                    .or_else(|| param(node, "url").map(str::to_string))
                    .context("fingerprint : ni cibles ni url")?;
                argv.extend(["--url".into(), url]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::VulnScan => {
            let mut entrees = 0;
            for port in ["donnees", "donnees2"] {
                if let Some(InputVal::File(f)) = inputs.get(port) {
                    argv.extend(["--entree".into(), f.display().to_string()]);
                    entrees += 1;
                }
            }
            if entrees == 0 {
                bail!("vuln_scan : aucune entrée connectée");
            }
            if let Some(b) = param(node, "base") {
                argv.extend(["--base".into(), b.to_string()]);
            }
            if let Some(s) = param(node, "severite_min") {
                argv.extend(["--severite-min".into(), s.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::VulnWeb => {
            if let Some(InputVal::File(f)) = inputs.get("donnees") {
                argv.extend(["--entree".into(), f.display().to_string()]);
            } else {
                let url = texte(inputs, node, "url")
                    .or_else(|| param(node, "url").map(str::to_string))
                    .context("vuln_web : ni entrée ni url")?;
                argv.extend(["--url".into(), url]);
            }
            if let Some(t) = param(node, "types") {
                argv.extend(["--types".into(), t.to_string()]);
            }
            if let Some(m) = param(node, "max") {
                argv.extend(["--max".into(), m.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::ExploitAuto => {
            if let Some(InputVal::File(f)) = inputs.get("vulns") {
                argv.extend(["--entree".into(), f.display().to_string()]);
            } else {
                bail!("exploit_auto : aucune vuln connectée");
            }
            if let Some(i) = param(node, "index") {
                argv.extend(["--index".into(), i.to_string()]);
            }
            if let Some(s) = param(node, "source") {
                argv.extend(["--source".into(), s.to_string()]);
            }
            if let Some(l) = param(node, "langue") {
                argv.extend(["--langue".into(), l.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::ExploitRun => {
            // --script et --entree s'excluent (clap conflicts_with).
            let entree = matches!(inputs.get("donnees"), Some(InputVal::File(_)));
            if let Some(InputVal::File(f)) = inputs.get("donnees") {
                argv.extend(["--entree".into(), f.display().to_string()]);
            }
            if !entree {
                let s = param(node, "script")
                    .context("exploit_run : ni exploit amont ni script sélectionné")?;
                argv.extend(["--script".into(), s.to_string()]);
            }
            if let Some(c) = texte(inputs, node, "cible") {
                argv.extend(["--cible".into(), c]);
            }
            if let Some(a) = param(node, "args") {
                argv.extend(["--args".into(), a.to_string()]);
            }
            if let Some(t) = param(node, "timeout_s") {
                argv.extend(["--timeout-s".into(), t.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::WordlistWeb => {
            if let Some(InputVal::File(f)) = inputs.get("donnees") {
                argv.extend(["--entree".into(), f.display().to_string()]);
            }
            if let Some(u) = texte(inputs, node, "url") {
                argv.extend(["--url".into(), u]);
            }
            if argv.iter().all(|a| a != "--entree" && a != "--url") {
                bail!("wordlist_web : ni entrée ni url");
            }
            if let Some(p) = param(node, "profondeur") {
                argv.extend(["--profondeur".into(), p.to_string()]);
            }
            if let Some(m) = param(node, "min_len") {
                argv.extend(["--min-len".into(), m.to_string()]);
            }
            if param(node, "emails") == Some("true") {
                argv.push("--emails".into());
            }
            if let Some(m) = param(node, "max") {
                argv.extend(["--max".into(), m.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::WordlistProfil => {
            if let Some(InputVal::File(f)) = inputs.get("mots") {
                argv.extend(["--entree".into(), f.display().to_string()]);
            }
            let a_mots = inputs.contains_key("mots");
            if !a_mots && param(node, "mots").is_none() {
                bail!("wordlist_profil : ni wordlist amont ni mots du profil");
            }
            if let Some(m) = param(node, "mots") {
                argv.extend(["--mots".into(), m.to_string()]);
            }
            if let Some(d) = param(node, "dates") {
                argv.extend(["--dates".into(), d.to_string()]);
            }
            if param(node, "leet") == Some("true") {
                argv.push("--leet".into());
            }
            if let Some(a) = param(node, "annees") {
                argv.extend(["--annees".into(), a.to_string()]);
            }
            if let Some(n) = param(node, "nums") {
                argv.extend(["--nums".into(), n.to_string()]);
            }
            if let Some(m) = param(node, "max") {
                argv.extend(["--max".into(), m.to_string()]);
            }
            arg_commun(&mut argv, node, out_txt, out_json);
        }
        NodeKind::Variable
        | NodeKind::Sortie
        | NodeKind::ShellRev
        | NodeKind::NcListen
        | NodeKind::Terminal
        | NodeKind::ScriptShell
        | NodeKind::Filtre
        | NodeKind::Condition
        | NodeKind::ForEach
        | NodeKind::Collecte => {
            bail!("un nœud virtuel n'a pas de binaire")
        }
    }
    Ok(argv)
}

/// Sortie JSON d'un nœud `variable` : {"value": "...", "type": "..."}.
pub fn sortie_variable(node: &Node) -> tp_proto::VariableFile {
    tp_proto::VariableFile {
        value: param(node, "value").unwrap_or_default().to_string(),
        ty: param(node, "type").unwrap_or("texte").to_string(),
    }
}
