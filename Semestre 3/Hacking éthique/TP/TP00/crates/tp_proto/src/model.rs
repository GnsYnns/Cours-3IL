//! Modèle de graphe de pipeline : nœuds, ports, arêtes, registre de types.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Type de données transitant sur un port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortType {
    /// Chaîne libre : IP, CIDR, URL, valeur de variable.
    Text,
    /// Liste d'hôtes actifs (sortie ping_sweep).
    Hotes,
    /// Liste de ports ouverts (sortie port_scan).
    Ports,
    /// Liste de chemins HTTP trouvés (sortie fuzzing_http).
    Chemins,
    /// Canal interactif vers un shell externe (sortie shell_rev).
    Session,
    /// Findings de vulnérabilités (sortie vuln_scan / vuln_web).
    Vulns,
    /// Liste de mots générée (sortie wordlist_web / wordlist_profil).
    Wordlist,
    /// Joker : accepte n'importe quel type amont (entrée du nœud sortie).
    Any,
}

impl PortType {
    /// Compatibilité sortie → entrée (`Any` accepte tout sauf `Session` :
    /// une session bidirectionnelle n'est pas un fichier de données).
    pub fn compatible(self, other: PortType) -> bool {
        if self == PortType::Session || other == PortType::Session {
            return self == other;
        }
        self == other || self == PortType::Any || other == PortType::Any
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortDir {
    In,
    Out,
}

/// Déclaration d'un port d'un type de nœud.
#[derive(Clone, Copy, Debug)]
pub struct PortSpec {
    pub name: &'static str,
    pub dir: PortDir,
    pub ty: PortType,
    /// Ports d'entrée partageant un même `group` non vide : au moins un
    /// port du groupe doit être connecté (ou le paramètre équivalent rempli).
    pub group: &'static str,
}

/// Nature d'un paramètre de nœud (pour l'IHM et la validation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Text,
    Number,
    Flag,
    Select(&'static [&'static str]),
    /// Texte multiligne (rendu <textarea>).
    TextArea,
    /// Wordlist : choix parmi les fichiers du répertoire wordlists
    /// (dropdown IHM + upload/édition/suppression via l'API).
    Wordlist,
    /// Script d'exploit : choix parmi les fichiers du répertoire exploits
    /// (dropdown IHM + upload/édition/suppression via l'API).
    Exploit,
}

/// Déclaration d'un paramètre éditable d'un type de nœud.
#[derive(Clone, Copy, Debug)]
pub struct ParamSpec {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: ParamKind,
    pub default: &'static str,
}

/// Type de nœud de la pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Variable,
    PingSweep,
    PortScan,
    FuzzingHttp,
    Sortie,
    ShellRev,
    Terminal,
    ScriptShell,
    Victime,
    Filtre,
    Condition,
    ForEach,
    Collecte,
    HashCrack,
    DnsEnum,
    BruteForce,
    WebCrawler,
    Fingerprint,
    NcListen,
    VulnScan,
    VulnWeb,
    ExploitAuto,
    ExploitRun,
    WordlistWeb,
    WordlistProfil,
}

impl NodeKind {
    pub const ALL: &'static [NodeKind] = &[
        NodeKind::Variable,
        NodeKind::PingSweep,
        NodeKind::PortScan,
        NodeKind::FuzzingHttp,
        NodeKind::HashCrack,
        NodeKind::DnsEnum,
        NodeKind::BruteForce,
        NodeKind::WebCrawler,
        NodeKind::Fingerprint,
        NodeKind::Filtre,
        NodeKind::Condition,
        NodeKind::ForEach,
        NodeKind::Collecte,
        NodeKind::Sortie,
        NodeKind::ShellRev,
        NodeKind::Terminal,
        NodeKind::ScriptShell,
        NodeKind::Victime,
        NodeKind::NcListen,
        NodeKind::VulnScan,
        NodeKind::VulnWeb,
        NodeKind::ExploitAuto,
        NodeKind::ExploitRun,
        NodeKind::WordlistWeb,
        NodeKind::WordlistProfil,
    ];

    pub fn spec(self) -> &'static NodeSpec {
        match self {
            NodeKind::Variable => &SPEC_VARIABLE,
            NodeKind::PingSweep => &SPEC_PING_SWEEP,
            NodeKind::PortScan => &SPEC_PORT_SCAN,
            NodeKind::FuzzingHttp => &SPEC_FUZZING,
            NodeKind::Sortie => &SPEC_SORTIE,
            NodeKind::ShellRev => &SPEC_SHELL_REV,
            NodeKind::Terminal => &SPEC_TERMINAL,
            NodeKind::ScriptShell => &SPEC_SCRIPT_SHELL,
            NodeKind::Victime => &SPEC_VICTIME,
            NodeKind::Filtre => &SPEC_FILTRE,
            NodeKind::Condition => &SPEC_CONDITION,
            NodeKind::ForEach => &SPEC_FOREACH,
            NodeKind::Collecte => &SPEC_COLLECTE,
            NodeKind::HashCrack => &SPEC_HASH_CRACK,
            NodeKind::DnsEnum => &SPEC_DNS_ENUM,
            NodeKind::BruteForce => &SPEC_BRUTE_FORCE,
            NodeKind::WebCrawler => &SPEC_WEB_CRAWLER,
            NodeKind::Fingerprint => &SPEC_FINGERPRINT,
            NodeKind::NcListen => &SPEC_NC_LISTEN,
            NodeKind::VulnScan => &SPEC_VULN_SCAN,
            NodeKind::VulnWeb => &SPEC_VULN_WEB,
            NodeKind::ExploitAuto => &SPEC_EXPLOIT_AUTO,
            NodeKind::ExploitRun => &SPEC_EXPLOIT_RUN,
            NodeKind::WordlistWeb => &SPEC_WORDLIST_WEB,
            NodeKind::WordlistProfil => &SPEC_WORDLIST_PROFIL,
        }
    }
}

/// Spécification statique d'un type de nœud.
pub struct NodeSpec {
    pub kind: NodeKind,
    pub label: &'static str,
    pub inputs: &'static [PortSpec],
    pub outputs: &'static [PortSpec],
    pub params: &'static [ParamSpec],
    /// Binaire lancé en sous-processus (None pour les nœuds virtuels).
    pub binary: Option<&'static str>,
}

const OUT_VALUE: PortSpec = PortSpec {
    name: "value",
    dir: PortDir::Out,
    ty: PortType::Text,
    group: "",
};

const IN_CIBLE: PortSpec = PortSpec {
    name: "cible",
    dir: PortDir::In,
    ty: PortType::Text,
    group: "source",
};

const IN_HOTES: PortSpec = PortSpec {
    name: "hotes",
    dir: PortDir::In,
    ty: PortType::Hotes,
    group: "source",
};

const IN_PORTS: PortSpec = PortSpec {
    name: "cibles",
    dir: PortDir::In,
    ty: PortType::Ports,
    group: "source",
};

const IN_URL: PortSpec = PortSpec {
    name: "url",
    dir: PortDir::In,
    ty: PortType::Text,
    group: "source",
};

const OUT_HOTES: PortSpec = PortSpec {
    name: "hotes",
    dir: PortDir::Out,
    ty: PortType::Hotes,
    group: "",
};

const OUT_PORTS: PortSpec = PortSpec {
    name: "ports_ouverts",
    dir: PortDir::Out,
    ty: PortType::Ports,
    group: "",
};

const OUT_CHEMINS: PortSpec = PortSpec {
    name: "resultats",
    dir: PortDir::Out,
    ty: PortType::Chemins,
    group: "",
};

const IN_RESULTATS: PortSpec = PortSpec {
    name: "resultats",
    dir: PortDir::In,
    ty: PortType::Any,
    group: "source",
};

/// Wordlist générée en amont (sortie wordlist_web / wordlist_profil).
const OUT_WORDLIST: PortSpec = PortSpec {
    name: "wordlist",
    dir: PortDir::Out,
    ty: PortType::Wordlist,
    group: "",
};

/// Port optionnel `mots` : quand connecté, la wordlist amont prime
/// sur le paramètre fichier (wordlist / passwords).
const IN_MOTS: PortSpec = PortSpec {
    name: "mots",
    dir: PortDir::In,
    ty: PortType::Wordlist,
    group: "",
};

const P_VITESSE: ParamSpec = ParamSpec {
    name: "vitesse",
    label: "Vitesse",
    kind: ParamKind::Select(&["lent", "moyen", "rapide"]),
    default: "moyen",
};

const P_THREADS: ParamSpec = ParamSpec {
    name: "threads",
    label: "Threads (0 = auto)",
    kind: ParamKind::Number,
    default: "0",
};

const P_CHAMP: ParamSpec = ParamSpec {
    name: "champ",
    label: "Champ (a.b.0.c, vide = racine)",
    kind: ParamKind::Text,
    default: "",
};

const P_OP: ParamSpec = ParamSpec {
    name: "op",
    label: "Opération",
    kind: ParamKind::Select(&[
        "existe",
        "egal",
        "different",
        "contient",
        "superieur",
        "inferieur",
        "regex",
    ]),
    default: "existe",
};

const P_VALEUR: ParamSpec = ParamSpec {
    name: "valeur",
    label: "Valeur de comparaison",
    kind: ParamKind::Text,
    default: "",
};

static SPEC_VARIABLE: NodeSpec = NodeSpec {
    kind: NodeKind::Variable,
    label: "Variable",
    inputs: &[],
    outputs: &[OUT_VALUE],
    params: &[
        ParamSpec {
            name: "label",
            label: "Nom",
            kind: ParamKind::Text,
            default: "variable",
        },
        ParamSpec {
            name: "type",
            label: "Type",
            kind: ParamKind::Select(&[
                "ip",
                "cidr",
                "url",
                "domaine",
                "sous-domaine",
                "port",
                "texte",
            ]),
            default: "texte",
        },
        ParamSpec {
            name: "value",
            label: "Valeur",
            kind: ParamKind::Text,
            default: "",
        },
    ],
    binary: None,
};

static SPEC_PING_SWEEP: NodeSpec = NodeSpec {
    kind: NodeKind::PingSweep,
    label: "Ping sweep",
    inputs: &[IN_CIBLE],
    outputs: &[OUT_HOTES],
    params: &[
        ParamSpec {
            name: "cible",
            label: "IP ou CIDR (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        P_VITESSE,
        P_THREADS,
        ParamSpec {
            name: "dns",
            label: "Résolution DNS inverse",
            kind: ParamKind::Flag,
            default: "true",
        },
    ],
    binary: Some("ping_sweep"),
};

static SPEC_PORT_SCAN: NodeSpec = NodeSpec {
    kind: NodeKind::PortScan,
    label: "Scan de ports",
    inputs: &[IN_CIBLE, IN_HOTES],
    outputs: &[OUT_PORTS],
    params: &[
        ParamSpec {
            name: "cible",
            label: "IP ou CIDR (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "ports",
            label: "Ports (commun, tous, web, 22,80, 1-1024)",
            kind: ParamKind::Text,
            default: "commun",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("port_scan"),
};

static SPEC_FUZZING: NodeSpec = NodeSpec {
    kind: NodeKind::FuzzingHttp,
    label: "Fuzzing HTTP",
    inputs: &[IN_PORTS, IN_URL, IN_MOTS],
    outputs: &[OUT_CHEMINS],
    params: &[
        ParamSpec {
            name: "url",
            label: "URL (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "wordlist",
            label: "Wordlist",
            kind: ParamKind::Wordlist,
            default: "/wordlists/mots.txt",
        },
        ParamSpec {
            name: "extensions",
            label: "Extensions (php,txt)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "codes",
            label: "Codes HTTP gardés",
            kind: ParamKind::Text,
            default: "200-399,401,403,405,500",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("fuzzing_http"),
};

static SPEC_SORTIE: NodeSpec = NodeSpec {
    kind: NodeKind::Sortie,
    label: "Sortie",
    inputs: &[IN_RESULTATS],
    outputs: &[],
    params: &[ParamSpec {
        name: "nom",
        label: "Nom du téléchargement",
        kind: ParamKind::Text,
        default: "resultats",
    }],
    binary: None,
};

const IN_SESSION: PortSpec = PortSpec {
    name: "session",
    dir: PortDir::In,
    ty: PortType::Session,
    group: "session",
};

static SPEC_SHELL_REV: NodeSpec = NodeSpec {
    kind: NodeKind::ShellRev,
    label: "Reverse shell",
    inputs: &[
        PortSpec {
            name: "ip",
            dir: PortDir::In,
            ty: PortType::Text,
            group: "ip",
        },
        PortSpec {
            name: "port",
            dir: PortDir::In,
            ty: PortType::Text,
            group: "port",
        },
    ],
    outputs: &[
        PortSpec {
            name: "terminal",
            dir: PortDir::Out,
            ty: PortType::Session,
            group: "",
        },
        PortSpec {
            name: "script",
            dir: PortDir::Out,
            ty: PortType::Session,
            group: "",
        },
    ],
    params: &[
        ParamSpec {
            name: "ip",
            label: "IP du shell (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "port",
            label: "Port du shell (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "reconnexions",
            label: "Tentatives de connexion",
            kind: ParamKind::Number,
            default: "10",
        },
    ],
    binary: None,
};

static SPEC_TERMINAL: NodeSpec = NodeSpec {
    kind: NodeKind::Terminal,
    label: "Terminal",
    inputs: &[IN_SESSION],
    outputs: &[],
    params: &[ParamSpec {
        name: "nom",
        label: "Nom de l'onglet",
        kind: ParamKind::Text,
        default: "term",
    }],
    binary: None,
};

static SPEC_SCRIPT_SHELL: NodeSpec = NodeSpec {
    kind: NodeKind::ScriptShell,
    label: "Script shell",
    inputs: &[IN_SESSION],
    outputs: &[PortSpec {
        name: "resultats",
        dir: PortDir::Out,
        ty: PortType::Any,
        group: "",
    }],
    params: &[
        ParamSpec {
            name: "commandes",
            label: "Commandes (une par ligne)",
            kind: ParamKind::TextArea,
            default: "id\nwhoami",
        },
        ParamSpec {
            name: "delai_ms",
            label: "Attente par commande (ms)",
            kind: ParamKind::Number,
            default: "500",
        },
    ],
    binary: None,
};

static SPEC_VICTIME: NodeSpec = NodeSpec {
    kind: NodeKind::Victime,
    label: "Victime (bind shell)",
    inputs: &[],
    outputs: &[],
    params: &[
        ParamSpec {
            name: "mode",
            label: "Mode",
            kind: ParamKind::Select(&["bind", "connect"]),
            default: "bind",
        },
        ParamSpec {
            name: "port",
            label: "Port (bind) ou port distant",
            kind: ParamKind::Number,
            default: "4444",
        },
        ParamSpec {
            name: "hote",
            label: "Hôte (mode connect)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "shell",
            label: "Shell à exécuter",
            kind: ParamKind::Text,
            default: "/bin/sh",
        },
    ],
    binary: Some("shell_tp04"),
};

const IN_DONNEES: PortSpec = PortSpec {
    name: "donnees",
    dir: PortDir::In,
    ty: PortType::Any,
    group: "source",
};

const OUT_ANY: PortSpec = PortSpec {
    name: "resultats",
    dir: PortDir::Out,
    ty: PortType::Any,
    group: "",
};

static SPEC_FILTRE: NodeSpec = NodeSpec {
    kind: NodeKind::Filtre,
    label: "Filtre",
    inputs: &[IN_DONNEES],
    outputs: &[OUT_ANY],
    params: &[P_CHAMP, P_OP, P_VALEUR],
    binary: None,
};

static SPEC_CONDITION: NodeSpec = NodeSpec {
    kind: NodeKind::Condition,
    label: "Condition",
    inputs: &[IN_DONNEES],
    outputs: &[PortSpec {
        name: "passe",
        dir: PortDir::Out,
        ty: PortType::Any,
        group: "",
    }],
    params: &[P_CHAMP, P_OP, P_VALEUR],
    binary: None,
};

static SPEC_FOREACH: NodeSpec = NodeSpec {
    kind: NodeKind::ForEach,
    label: "Pour chaque",
    inputs: &[PortSpec {
        name: "liste",
        dir: PortDir::In,
        ty: PortType::Any,
        group: "source",
    }],
    outputs: &[PortSpec {
        name: "item",
        dir: PortDir::Out,
        ty: PortType::Any,
        group: "",
    }],
    params: &[
        ParamSpec {
            name: "champ",
            label: "Chemin du tableau (vide = racine)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "max",
            label: "Nb max d'items",
            kind: ParamKind::Number,
            default: "100",
        },
    ],
    binary: None,
};

static SPEC_COLLECTE: NodeSpec = NodeSpec {
    kind: NodeKind::Collecte,
    label: "Collecte",
    inputs: &[IN_RESULTATS],
    outputs: &[OUT_ANY],
    params: &[],
    binary: None,
};

static SPEC_HASH_CRACK: NodeSpec = NodeSpec {
    kind: NodeKind::HashCrack,
    label: "Cassage de hash",
    inputs: &[
        PortSpec {
            name: "hashes",
            dir: PortDir::In,
            ty: PortType::Text,
            group: "source",
        },
        IN_MOTS,
    ],
    outputs: &[OUT_ANY],
    params: &[
        ParamSpec {
            name: "hashes",
            label: "Hashs (virgules, si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "algo",
            label: "Algorithme",
            kind: ParamKind::Select(&["md5", "sha1", "sha256"]),
            default: "md5",
        },
        ParamSpec {
            name: "wordlist",
            label: "Wordlist de mots de passe",
            kind: ParamKind::Wordlist,
            default: "/wordlists/mdp.txt",
        },
    ],
    binary: Some("hash_crack"),
};

static SPEC_DNS_ENUM: NodeSpec = NodeSpec {
    kind: NodeKind::DnsEnum,
    label: "Énumération DNS",
    inputs: &[
        PortSpec {
            name: "domaine",
            dir: PortDir::In,
            ty: PortType::Text,
            group: "source",
        },
        IN_MOTS,
    ],
    outputs: &[OUT_HOTES],
    params: &[
        ParamSpec {
            name: "domaine",
            label: "Domaine (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "wordlist",
            label: "Wordlist de sous-domaines",
            kind: ParamKind::Wordlist,
            default: "/wordlists/sous-domaines.txt",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("dns_enum"),
};

static SPEC_BRUTE_FORCE: NodeSpec = NodeSpec {
    kind: NodeKind::BruteForce,
    label: "Brute force",
    inputs: &[IN_CIBLE, IN_MOTS],
    outputs: &[PortSpec {
        name: "trouvees",
        dir: PortDir::Out,
        ty: PortType::Any,
        group: "",
    }],
    params: &[
        ParamSpec {
            name: "cible",
            label: "Hôte ou hôte:port (si non connecté)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "service",
            label: "Service",
            kind: ParamKind::Select(&["ftp", "http-basic", "http-form"]),
            default: "ftp",
        },
        ParamSpec {
            name: "port",
            label: "Port (0 = défaut du service)",
            kind: ParamKind::Number,
            default: "0",
        },
        ParamSpec {
            name: "chemin",
            label: "Chemin du formulaire (http-form)",
            kind: ParamKind::Text,
            default: "/login.php",
        },
        ParamSpec {
            name: "champ_user",
            label: "Champ utilisateur (http-form)",
            kind: ParamKind::Text,
            default: "username",
        },
        ParamSpec {
            name: "champ_pass",
            label: "Champ mot de passe (http-form)",
            kind: ParamKind::Text,
            default: "password",
        },
        ParamSpec {
            name: "marqueur",
            label: "Regex succès (vide = redirection 3xx)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "users",
            label: "Fichier d'utilisateurs",
            kind: ParamKind::Wordlist,
            default: "/wordlists/users.txt",
        },
        ParamSpec {
            name: "passwords",
            label: "Fichier de mots de passe",
            kind: ParamKind::Wordlist,
            default: "/wordlists/mdp.txt",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("brute_force"),
};

static SPEC_WEB_CRAWLER: NodeSpec = NodeSpec {
    kind: NodeKind::WebCrawler,
    label: "Crawler web",
    inputs: &[IN_URL],
    outputs: &[OUT_ANY],
    params: &[
        ParamSpec {
            name: "url",
            label: "URL de départ (si non connectée)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "profondeur",
            label: "Profondeur (0 = page seule, 1 = suit les liens)",
            kind: ParamKind::Select(&["0", "1"]),
            default: "0",
        },
        ParamSpec {
            name: "max_pages",
            label: "Pages max",
            kind: ParamKind::Number,
            default: "50",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("web_crawler"),
};

static SPEC_FINGERPRINT: NodeSpec = NodeSpec {
    kind: NodeKind::Fingerprint,
    label: "Empreinte HTTP",
    inputs: &[IN_PORTS, IN_URL],
    outputs: &[OUT_ANY],
    params: &[
        ParamSpec {
            name: "url",
            label: "URL (si non connectée)",
            kind: ParamKind::Text,
            default: "",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("fingerprint"),
};

static SPEC_NC_LISTEN: NodeSpec = NodeSpec {
    kind: NodeKind::NcListen,
    label: "Écoute TCP",
    inputs: &[],
    outputs: &[
        PortSpec {
            name: "terminal",
            dir: PortDir::Out,
            ty: PortType::Session,
            group: "",
        },
        PortSpec {
            name: "script",
            dir: PortDir::Out,
            ty: PortType::Session,
            group: "",
        },
    ],
    params: &[ParamSpec {
        name: "port",
        label: "Port d'écoute",
        kind: ParamKind::Number,
        default: "4444",
    }],
    binary: None,
};

const OUT_VULNS: PortSpec = PortSpec {
    name: "vulns",
    dir: PortDir::Out,
    ty: PortType::Vulns,
    group: "",
};

/// Second document amont optionnel (ex. scan + fingerprint fusionnés).
const IN_DONNEES2: PortSpec = PortSpec {
    name: "donnees2",
    dir: PortDir::In,
    ty: PortType::Any,
    group: "",
};

static SPEC_VULN_SCAN: NodeSpec = NodeSpec {
    kind: NodeKind::VulnScan,
    label: "Scan vulns",
    inputs: &[IN_DONNEES, IN_DONNEES2],
    outputs: &[OUT_VULNS],
    params: &[
        ParamSpec {
            name: "base",
            label: "Base de signatures",
            kind: ParamKind::Wordlist,
            default: "/wordlists/vulns.json",
        },
        ParamSpec {
            name: "severite_min",
            label: "Sévérité min",
            kind: ParamKind::Select(&["info", "low", "medium", "high", "critical"]),
            default: "info",
        },
    ],
    binary: Some("vuln_scan"),
};

static SPEC_VULN_WEB: NodeSpec = NodeSpec {
    kind: NodeKind::VulnWeb,
    label: "Vulns web",
    inputs: &[IN_DONNEES],
    outputs: &[OUT_VULNS],
    params: &[
        ParamSpec {
            name: "url",
            label: "URL cible (si non connectée)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "types",
            label: "Sondes (sqli,lfi,xss)",
            kind: ParamKind::Text,
            default: "sqli,lfi,xss",
        },
        ParamSpec {
            name: "max",
            label: "URLs max",
            kind: ParamKind::Number,
            default: "50",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("vuln_web"),
};

static SPEC_EXPLOIT_AUTO: NodeSpec = NodeSpec {
    kind: NodeKind::ExploitAuto,
    label: "Exploit auto",
    inputs: &[PortSpec {
        name: "vulns",
        dir: PortDir::In,
        ty: PortType::Vulns,
        group: "source",
    }],
    outputs: &[OUT_ANY],
    params: &[
        ParamSpec {
            name: "source",
            label: "Source des exploits",
            kind: ParamKind::Select(&["auto", "local", "distant"]),
            default: "auto",
        },
        ParamSpec {
            name: "langue",
            label: "Langue préférée",
            kind: ParamKind::Select(&["shell", "rust", "python", "tout"]),
            default: "shell",
        },
        ParamSpec {
            name: "index",
            label: "Index local",
            kind: ParamKind::Wordlist,
            default: "/wordlists/exploits-index.json",
        },
    ],
    binary: Some("exploit_auto"),
};

static SPEC_EXPLOIT_RUN: NodeSpec = NodeSpec {
    kind: NodeKind::ExploitRun,
    label: "Lancer exploit",
    inputs: &[IN_CIBLE, IN_DONNEES],
    outputs: &[OUT_ANY],
    params: &[
        ParamSpec {
            name: "cible",
            label: "Cible IP (si non connectée)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "script",
            label: "Script d'exploit",
            kind: ParamKind::Exploit,
            default: "",
        },
        ParamSpec {
            name: "args",
            label: "Arguments ({ip} {port} substitués)",
            kind: ParamKind::Text,
            default: "{ip}",
        },
        ParamSpec {
            name: "timeout_s",
            label: "Timeout (s)",
            kind: ParamKind::Number,
            default: "30",
        },
    ],
    binary: Some("exploit_run"),
};

static SPEC_WORDLIST_WEB: NodeSpec = NodeSpec {
    kind: NodeKind::WordlistWeb,
    label: "Wordlist web",
    inputs: &[IN_URL, IN_DONNEES],
    outputs: &[OUT_WORDLIST],
    params: &[
        ParamSpec {
            name: "url",
            label: "URL de départ (si non connectée)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "profondeur",
            label: "Profondeur (0 = page seule, 1 = suit les liens)",
            kind: ParamKind::Select(&["0", "1"]),
            default: "1",
        },
        ParamSpec {
            name: "min_len",
            label: "Longueur min des mots",
            kind: ParamKind::Number,
            default: "3",
        },
        ParamSpec {
            name: "emails",
            label: "Extraire les e-mails",
            kind: ParamKind::Flag,
            default: "false",
        },
        ParamSpec {
            name: "max",
            label: "Mots max",
            kind: ParamKind::Number,
            default: "500",
        },
        P_VITESSE,
        P_THREADS,
    ],
    binary: Some("wordlist_web"),
};

static SPEC_WORDLIST_PROFIL: NodeSpec = NodeSpec {
    kind: NodeKind::WordlistProfil,
    label: "Wordlist profil",
    inputs: &[IN_MOTS],
    outputs: &[OUT_WORDLIST],
    params: &[
        ParamSpec {
            name: "mots",
            label: "Mots du profil (prénom,nom,surnom,animal…)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "dates",
            label: "Dates (jjmmaaaa ou aaaa, virgules)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "leet",
            label: "Variantes leet (a4 e3 o0 i1 s5 t7)",
            kind: ParamKind::Flag,
            default: "false",
        },
        ParamSpec {
            name: "annees",
            label: "Plage d'années (ex. 1980-2030, vide = off)",
            kind: ParamKind::Text,
            default: "",
        },
        ParamSpec {
            name: "nums",
            label: "Suffixes numériques 0..n",
            kind: ParamKind::Number,
            default: "99",
        },
        ParamSpec {
            name: "max",
            label: "Candidats max",
            kind: ParamKind::Number,
            default: "20000",
        },
    ],
    binary: Some("wordlist_profil"),
};

/// Un nœud instancié dans le graphe.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    /// Position x/y sur le canvas (IHM).
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    /// Valeurs des paramètres (clés = `ParamSpec::name`).
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

/// Référence à un port d'un nœud.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortRef {
    pub node: String,
    pub port: String,
}

/// Une arête : sortie d'un nœud → entrée d'un autre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub from: PortRef,
    pub to: PortRef,
}

/// Une pipeline complète.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pipeline {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub edges: Vec<Edge>,
}
