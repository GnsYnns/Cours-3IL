//! Persistance : pipelines et runs en fichiers JSON sous le répertoire data.

use anyhow::{Context, bail};
use std::path::{Path, PathBuf};
use tp_proto::model::Pipeline;

/// Store fichier : `<dir>/pipelines/*.json`, `<dir>/runs/*.json`.
#[derive(Clone)]
pub struct Store {
    pub dir: PathBuf,
}

fn nom_valide(nom: &str) -> bool {
    !nom.is_empty()
        && nom
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '.')
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(dir.join("pipelines"));
        let _ = std::fs::create_dir_all(dir.join("runs"));
        Self { dir }
    }

    fn fichier(&self, nom: &str) -> anyhow::Result<PathBuf> {
        if !nom_valide(nom) {
            bail!("nom de pipeline invalide : '{nom}'");
        }
        Ok(self.dir.join("pipelines").join(format!("{nom}.json")))
    }

    pub fn sauvegarder(&self, p: &Pipeline) -> anyhow::Result<()> {
        let f = self.fichier(&p.name)?;
        let fd =
            std::fs::File::create(&f).with_context(|| format!("création de {}", f.display()))?;
        serde_json::to_writer_pretty(fd, p)?;
        Ok(())
    }

    pub fn charger(&self, nom: &str) -> anyhow::Result<Pipeline> {
        let f = self.fichier(nom)?;
        tp_proto::lire_json(&f)
    }

    pub fn supprimer(&self, nom: &str) -> anyhow::Result<()> {
        let f = self.fichier(nom)?;
        if !f.exists() {
            bail!("pipeline '{nom}' introuvable");
        }
        std::fs::remove_file(&f)?;
        Ok(())
    }

    pub fn lister(&self) -> Vec<String> {
        let dir = self.dir.join("pipelines");
        let mut v: Vec<String> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter_map(|e| {
                        e.file_name()
                            .to_str()
                            .and_then(|n| n.strip_suffix(".json"))
                            .map(|s| s.to_string())
                    })
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    }

    /// Amorce les pipelines d'exemple depuis un répertoire (fichiers `*.json`).
    /// N'écrase jamais une pipeline existante portant le même nom.
    /// Renvoie le nombre de pipelines importées.
    pub fn semer_depuis(&self, dir: &Path) -> usize {
        let mut n = 0;
        let Ok(rd) = std::fs::read_dir(dir) else {
            return 0;
        };
        for e in rd.filter_map(|e| e.ok()) {
            let f = e.path();
            if f.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let Ok(pipe) = tp_proto::lire_json::<Pipeline>(&f) else {
                eprintln!("[!] exemple ignoré (JSON illisible) : {}", f.display());
                continue;
            };
            if !tp_proto::validate::validate(&pipe).is_empty() {
                eprintln!("[!] exemple ignoré (invalide) : {}", f.display());
                continue;
            }
            if self.fichier(&pipe.name).map(|p| p.exists()).unwrap_or(true) {
                continue;
            }
            if self.sauvegarder(&pipe).is_ok() {
                n += 1;
            }
        }
        n
    }

    /// Historique des runs : `<dir>/runs/<id>/run.json`.
    pub fn sauvegarder_run(&self, info: &crate::actors::RunInfo) {
        let d = self.dir.join("runs").join(&info.id);
        let _ = std::fs::create_dir_all(&d);
        if let Ok(f) = std::fs::File::create(d.join("run.json")) {
            let _ = serde_json::to_writer_pretty(f, info);
        }
    }

    pub fn charger_run(&self, id: &str) -> Option<crate::actors::RunInfo> {
        let f = self.dir.join("runs").join(id).join("run.json");
        tp_proto::lire_json(&f).ok()
    }

    pub fn lister_runs(&self) -> Vec<crate::actors::RunInfo> {
        let dir = self.dir.join("runs");
        let mut v: Vec<crate::actors::RunInfo> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter(|e| e.path().is_dir())
                    .filter_map(|e| tp_proto::lire_json(&e.path().join("run.json")).ok())
                    .collect()
            })
            .unwrap_or_default();
        v.sort_by(|a, b| b.started.cmp(&a.started));
        v
    }

    /// Répertoire d'un run (artefacts des nœuds).
    pub fn dir_run(&self, id: &str) -> PathBuf {
        self.dir.join("runs").join(id)
    }

    /// Artefact d'un nœud dans un run : `runs/<run>/<node>.<json|txt>`.
    /// Renvoie le chemin s'il existe (noms assainis, extension restreinte).
    pub fn fichier_run_node(&self, run: &str, node: &str, ext: &str) -> Option<PathBuf> {
        if !nom_valide(run) || !nom_valide(node) || !matches!(ext, "json" | "txt") {
            return None;
        }
        let p = self.dir_run(run).join(format!("{node}.{ext}"));
        p.exists().then_some(p)
    }

    pub fn chemin_existe(&self, p: &Path) -> bool {
        p.starts_with(&self.dir) && p.exists()
    }
}
