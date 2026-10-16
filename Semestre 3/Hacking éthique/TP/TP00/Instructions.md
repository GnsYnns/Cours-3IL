# TP00 — Cahier des charges : système de lancement de pipelines en Rust

## 1. Objectif

Mettre en place une plateforme de **lancement de scripts en pipeline** pour les
TP de hacking éthique, réécrite en **Rust** pour la rapidité d'exécution et le
multithreading. Le système permet de chaîner des outils : *script 1 → script 2 →
script 3 avec les résultats de script 2*, à travers un éditeur visuel de graphes.

Exemple de pipeline cible :

```
variable (CIDR) → ping_sweep → port_scan → fuzzing_http
```

Le produit est destiné à un **usage laboratoire / TP uniquement**.

## 2. Architecture retenue

**Architecture orientée événements, basée sur des acteurs, avec séparation
IHM/moteur.**

```
┌──────────────────────┐   REST + WebSocket    ┌───────────────────────────┐
│  IHM (Leptos/WASM)   │ ◄───────────────────► │  Moteur (Rust + Tokio)    │
│  navigateur, nginx   │   JSON / NDJSON       │  acteurs → sous-processus │
└──────────────────────┘                       └───────────────────────────┘
        frontend                              backend d'exécution
```

- **Séparation IHM/moteur** : l'interface n'exécute jamais de scan. Elle
  communique de manière **asynchrone** avec le cœur via HTTP (REST) et
  WebSocket.
- **Acteurs typés écrits à la main sur Tokio** (pas de framework acteurs) :
  c'est l'approche offrant le plus de garanties à la compilation (messages
  typés, supervision explicite), la plus performante et la plus lisible pour un
  TP. Communication par `mpsc`/`oneshot`/broadcast channels Tokio.
- Hiérarchie d'acteurs :
  - **`Engine` (orchestrateur)** : reçoit les commandes (lancer, stopper, CRUD
    pipelines), valide les graphes, démarre les runs.
  - **`RunActor`** (un par exécution) : ordonnancement topologique du DAG,
    propagation des résultats JSON entre nœuds, gestion des échecs.
  - **`NodeActor`** (un par nœud de la run) : spawne le sous-processus outil,
    lit son stdout/stderr en continu, relaie les événements NDJSON.
  - **`EventBus`** : canal broadcast ; chaque événement est reçu par l'API
    WebSocket (temps réel) et persisté en fichier.
- **Exécution des nœuds en sous-processus** : chaque nœud outil est un binaire
  Rust indépendant lancé par le moteur ; la sortie JSON du nœud amont devient
  l'entrée du nœud aval (fichier `--*-json` ou valeur texte pour les variables).

## 3. Composants (workspace Cargo)

| Crate          | Rôle                                                              |
|----------------|-------------------------------------------------------------------|
| `tp_proto`     | Modèle partagé : graphe (nœuds, ports typés, arêtes), validation, protocole d'événements, formats de fichiers JSON/NDJSON |
| `tp_common`    | Runtime commun des outils : pool de workers, pause/stop, progression, sortie `.txt` + `.json`, état de reprise, profils de vitesse |
| `ping_sweep`   | Outil : découverte d'hôtes (IP/CIDR), latence, TTL, DNS inverse — remplace `TP01/ping_sweep.py` |
| `port_scan`    | Outil : scan TCP connect, catégories de ports, bannières — remplace `TP02/port_scan.py` |
| `fuzzing_http` | Outil : fuzzing de chemins HTTP/S, wordlist, extensions, filtres de codes — remplace `TP03/fuzzing_http.py` |
| `shell_tp04`   | Outil : pont TCP↔shell asynchrone (modes `bind`/`connect`, `--shell`) — remplace `TP04/TP04.rs` |
| `hash_crack`   | Outil : cassage de hash `md5`/`sha1`/`sha256` par wordlist |
| `dns_enum`     | Outil : énumération de sous-domaines (wordlist + résolution), sortie au format `hotes` chaînable vers `port_scan` |
| `brute_force`  | Outil : brute force `ftp`, `http-basic` et `http-form` (POST `username`/`password`, succès = 3xx ou marqueur) |
| `web_crawler`  | Outil : extraction de liens `href`/`src` depuis une page (même origine, normalisés) |
| `fingerprint`  | Outil : empreinte HTTP (status, `Server`, `<title>`, headers, `Location`) par cible |
| `vuln_scan`    | Outil : détection de vulns par signatures `produit`+version (`wordlists/vulns.json`) |
| `vuln_web`     | Outil : sondes web actives (sqli, lfi, xss réfléchi) — labo autorisé |
| `exploit_auto` | Outil : résolution vuln → exploit (index local, repli Exploit-DB, cache `/exploits`) |
| `exploit_run`  | Outil : exécution d'un exploit (`.sh`/`.py`/binaire), substitution `{ip}`/`{port}` |
| `wordlist_web` | Outil : wordlist par crawl d'un site (mots du texte visible, e-mails) — inspiré CeWL |
| `wordlist_profil` | Outil : candidats mots de passe par profil (mots, dates, leet, années) — inspiré CUPP |
| `engine`       | Moteur : acteurs Tokio, API REST + WebSocket (axum), sessions shell, régions `foreach`, persistance fichiers, CRUD wordlists et exploits |
| `ihm`          | Frontend Leptos/WASM : éditeur de graphes façon n8n + terminaux |

## 4. Modèle de pipeline (JSON structuré)

Une pipeline est un **DAG** de nœuds typés connectés par leurs ports :

```json
{
  "name": "recon-web",
  "nodes": [
    { "id": "cidr",  "kind": "variable",    "x": 60,  "y": 140,
      "params": { "value": "192.168.1.0/24" } },
    { "id": "sweep", "kind": "ping_sweep",  "x": 300, "y": 140,
      "params": { "vitesse": "moyen" } },
    { "id": "scan",  "kind": "port_scan",   "x": 540, "y": 140,
      "params": { "ports": "web" } },
    { "id": "fuzz",  "kind": "fuzzing_http","x": 780, "y": 140,
      "params": { "wordlist": "mots.txt" } }
  ],
  "edges": [
    { "from": { "node": "cidr",  "port": "value" },
      "to":   { "node": "sweep", "port": "cible" } },
    { "from": { "node": "sweep", "port": "hotes" },
      "to":   { "node": "scan",  "port": "hotes" } },
    { "from": { "node": "scan",  "port": "ports_ouverts" },
      "to":   { "node": "fuzz",  "port": "cibles" } }
  ]
}
```

Exemples complets : `exemples/recon-web.json`, `exemples/shell-lab.json`,
`exemples/recon-boucle.json` (foreach), `exemples/crack-hash.json`,
`exemples/dns-recon.json` (condition).

### Types de nœuds et ports

| Nœud           | Entrées                       | Sorties           | Variables fixes (params)                |
|----------------|-------------------------------|-------------------|-----------------------------------------|
| `variable`     | —                             | `value` (Text)    | `label`, `type` (liste : `ip`, `cidr`, `url`, `domaine`, `sous-domaine`, `port`, `texte`), `value` |
| `ping_sweep`   | `cible` (Text)                | `hotes` (Hotes)   | `vitesse`, `threads`, `dns`             |
| `port_scan`    | `hotes` (Hotes) / `cible` (Text) | `ports_ouverts` (Ports) | `ports` (`commun`, `tous`, `web`, `22,80`, `1-1024`), `vitesse`, `threads` |
| `fuzzing_http` | `cibles` (Ports) / `url` (Text) / `mots` (Wordlist) | `resultats` (Chemins) | `url`, `wordlist`, `extensions`, `codes`, `vitesse`, `threads` |
| `sortie`       | `resultats` (Any)             | —                 | `nom` (nom du téléchargement)           |
| `victime`      | —                             | —                 | `mode` (`bind`/`connect`), `port`, `hote`, `shell` |
| `shell_rev`    | `ip`, `port` (Text)           | `terminal`, `script` (Session) | `ip`, `port` (si non connectés), `reconnexions` |
| `terminal`     | `session` (Session)           | —                 | `nom` (libellé de l'onglet)             |
| `script_shell` | `session` (Session)           | `resultats` (Any) | `commandes` (zone multiligne, une par ligne), `delai_ms` |
| `filtre`       | `donnees` (Any)               | `resultats` (Any) | `champ`, `op`, `valeur` (prédicat) |
| `condition`    | `donnees` (Any)               | `passe` (Any)     | `champ`, `op`, `valeur` (prédicat) |
| `for_each`     | `liste` (Any)                 | `item` (Any)      | `champ` (chemin du tableau, vide = racine), `max` |
| `collecte`     | `resultats` (Any)             | `resultats` (Any) | — |
| `hash_crack`   | `hashes` (Text) / `mots` (Wordlist) | `resultats` (Any) | `hashes` (virgules, si non connecté), `algo`, `wordlist`, `vitesse`, `threads` |
| `dns_enum`     | `domaine` (Text) / `mots` (Wordlist) | `hotes` (Hotes)   | `domaine` (si non connecté), `wordlist`, `vitesse`, `threads` |
| `brute_force`  | `cible` (Text) / `mots` (Wordlist) | `trouvees` (Any)  | `cible` (si non connectée), `service` (`ftp`/`http-basic`/`http-form`), `port`, `chemin`, `champ_user`, `champ_pass`, `marqueur`, `users`, `passwords`, `vitesse`, `threads` |
| `web_crawler`  | `url` (Text)                  | `resultats` (Any) | `url` (si non connectée), `profondeur` (0/1), `max_pages`, `vitesse`, `threads` |
| `fingerprint`  | `cibles` (Ports) / `url` (Text) | `resultats` (Any) | `url` (si non connectée), `vitesse`, `threads` |
| `nc_listen`    | —                             | `terminal`, `script` (Session) | `port` d'écoute |
| `vuln_scan`    | `donnees`, `donnees2` (Any)   | `vulns` (Vulns)   | `base` (signatures), `severite_min` |
| `vuln_web`     | `donnees` (Any)               | `vulns` (Vulns)   | `url` (si non connectée), `types` (`sqli,lfi,xss`), `max`, `vitesse`, `threads` |
| `exploit_auto` | `vulns` (Vulns)               | `resultats` (Any) | `source` (`auto`/`local`/`distant`), `langue`, `index` |
| `exploit_run`  | `cible` (Text), `donnees` (Any) | `resultats` (Any) | `cible`, `script` (dropdown exploits), `args` (`{ip}`/`{port}`), `timeout_s` |
| `wordlist_web` | `url` (Text), `donnees` (Any) | `wordlist` (Wordlist) | `url` (si non connectée), `profondeur` (0/1), `min_len`, `emails`, `max`, `vitesse`, `threads` |
| `wordlist_profil` | `mots` (Wordlist, optionnel) | `wordlist` (Wordlist) | `mots` (profil, virgules), `dates`, `leet`, `annees`, `nums`, `max` |

#### Nœuds de flux

- **`filtre`** : prédicat `champ`/`op`/`valeur` sur le JSON amont. `champ` est
  un chemin pointé (`a.b.0.c`, `[]` = éléments d'un tableau,
  `ports[].port` = sous-champ). Ops : `existe`, `egal`, `different`,
  `contient` (sous-chaîne ou clé), `superieur`, `inferieur`, `regex`.
  Produit `{"tool":"filtre","items":[…]}`.
- **`condition`** : même prédicat ; s'il est vrai l'amont passe sur `passe`,
  sinon le nœud est **`skipped`** — statut qui se propage aux descendants
  (affichés grisés) sans erreur : la branche est simplement désactivée.
- **`for_each`** : éclate le tableau amont en `item` (un fichier par élément).
  Sa **région** — les descendants jusqu'au premier `collecte` — est exécutée
  **une fois par item, en parallèle** ; les fichiers item sont des documents
  `{"tool":"foreach_item","item":…}` que les lecteurs `--hotes-json` /
  `--cibles-json` acceptent comme élément unitaire.
- **`collecte`** : frontière de région ; fusionne les sorties de chaque
  instance en `{"tool":"collecte","items":[…]}`.

Les boucles imbriquées (un `for_each` dans la région d'un autre `for_each`)
sont refusées à la validation (`BoucleImbriquee`).

#### Nœuds de session (TP04)

Le port **`Session`** transporte une session shell bidirectionnelle et n'est
compatible qu'avec lui-même (et `Any` ne l'accepte pas : une session n'est pas
un fichier JSON).

- **`victime`** lance le binaire `shell_tp04` (port async de `TP04.rs`) : en
  mode `bind` il ouvre un shell écoutant sur `port` ; en mode `connect` il se
  connecte à `hote:port`. Il émet `ready` dès que le pont TCP↔shell est actif.
- **`shell_rev`** est la session : le moteur maintient une socket TCP vers
  `ip:port` (paramètres ou entrées connectées à des variables — la cible peut
  être **externe** au conteneur). Ses deux sorties `Session` peuvent être
  utilisées **en parallèle**.
- **`terminal`** rend la session interactive dans le panneau bas de l'IHM
  (un onglet par nœud terminal connecté, saisie de commandes, echo local).
- **`script_shell`** injecte automatiquement ses `commandes` (une par ligne)
  dans la session amont, attend `delai_ms` de sortie après chacune, et produit
  un artefact JSON `{"tool":"script_shell","commandes":[{commande,sortie}]}`
  branchable sur un nœud `sortie`.
- **`nc_listen`** est l'inverse de `shell_rev` : le moteur **écoute** sur
  `port` (bind `0.0.0.0` dans le conteneur) et attend une connexion entrante
  — le cas typique du reverse shell qui rappelle la plateforme. `Ready` est
  émis dès qu'un pair se connecte ; les sorties `terminal`/`script`
  fonctionnent comme celles de `shell_rev`.

Un nœud de session est **long-vivant** : après le signal `ready` il reste en
`running` tant que la socket est ouverte, sans bloquer le DAG — ses dépendants
démarrent dès `ready`, pas à son `done`. La run se termine quand le graphe est
déroulé ; les sessions encore ouvertes sont fermées par **Stop**.

Exemple : `exemples/shell-lab.json` (victime bind + shell_rev + terminal +
script_shell → sortie).

#### Nœuds vulnérabilités et exploits

Le port **`Vulns`** (orange) transporte un `VulnFile` — findings typés
(`cible`, `produit`, `version`, `vuln`, `cve`, `severite`, `refs`) :

- **`vuln_scan`** : correspondance de signatures. Extrait les couples
  `produit`/`version` des documents amont (bannières `port_scan`, `Server:` de
  `fingerprint`, pages du `web_crawler`, `collecte`) et les compare à
  `wordlists/vulns.json` — entrées `produit` + contrainte de version
  (`version` exacte, `prefixe`, plage `version_min`/`version_max`) + `vuln`,
  `cve`, `severite` (`info`…`critical`), `refs`. Son **second port `donnees2`**
  (optionnel) permet de fusionner deux sources (bannières TCP *et* empreintes
  HTTP). `severite_min` filtre le résultat.
- **`vuln_web`** : sondes actives — injecte des marqueurs SQLi / LFI / XSS
  réfléchi dans les paramètres des URLs amont (crawler, fuzz, ou `--url`) et
  détecte les signatures d'erreur/reflet dans les réponses. Borné par `max`
  URLs et `types` — **labo autorisé uniquement**.
- **`exploit_auto`** : pour chaque vuln, cherche d'abord dans
  `wordlists/exploits-index.json` (produit + mot-clé vuln, ou CVE exacte), puis
  — si `source` = `auto`/`distant` — dans l'index CSV d'Exploit-DB (mis en
  cache `/data/exploitdb.csv`) et télécharge le script dans `/exploits/`.
  Échec distant = repli gracieux sur le local. `langue` note la préférence
  (`shell` par défaut).
- **`exploit_run`** : exécute l'exploit du document amont (`--entree`) *ou* le
  script choisi dans le dropdown `script` (`/api/exploits` : upload/édition/
  suppression comme les wordlists). `.sh` → `bash`, `.py` → `python3`,
  binaire → direct ; `args` substitue `{ip}`/`{port}` depuis `cible`
  (paramètre, entrée, ou la cible de la vuln amont) ; `timeout_s` tue tout le
  groupe de processus. La **sortie est un log JSON**, pas une session : le
  shell s'obtient via `shell_rev` (bind shell sur la cible) ou `nc_listen`
  (reverse shell qui rappelle la plateforme).

#### Nœuds wordlists générées (CeWL / CUPP)

Le port **`Wordlist`** (teal) transporte un `WordlistFile`
`{"tool":…,"mots":[…],"emails":[…]}` — une liste de mots générée dans la
pipeline, chaînable vers les ports **`mots`** optionnels de `brute_force`
(mots de passe), `hash_crack`, `fuzzing_http` et `dns_enum`. Quand `mots`
est connecté, la wordlist amont **prime sur** le paramètre fichier.

- **`wordlist_web`** (inspiré CeWL) : récupère les URLs amont (variable,
  crawler, fingerprint) à profondeur 0/1, extrait les mots du texte visible
  (≥ `min_len`, triés par fréquence) et optionnellement les e-mails. Sortie
  texte = un mot par ligne (wordlist réutilisable telle quelle).
- **`wordlist_profil`** (inspiré CUPP) : combine les mots du profil
  (`mots` = prénom, nom, surnom, animal… virgulés) avec des suffixes —
  `dates` (`jjmmaaaa` → +`aaaa`, `jjmm`), `annees` (plage `1980-2030`),
  `nums` (0..n) — plus les formes `Capitalize` et `leet` (a4 e3 i1 o0 s5 t7)
  et la concat de paires. Cap `max` (20 000 par défaut). Une wordlist amont
  peut être fusionnée via son entrée `mots`.
- **`brute_force` mode `http-form`** : POST urlencodé
  `champ_user`/`champ_pass` sur `cible`+`chemin` (`http://h/` + `/login.php`).
  Succès = redirection 3xx par défaut, ou `marqueur` (texte dans le corps)
  quand renseigné.

Exemples : `exemples/cewl-fuzz.json` (`wordlist_web` → `fuzzing_http`),
`exemples/brute-login-php.json` (`wordlist_profil` → `brute_force`
http-form), `exemples/recon-php-lounge.json` (fingerprint + crawler +
vuln_web sur un site PHP).

Pipeline de bout en bout fournie :
**`exemples/metasploitable-shell.json`** — `variable ip` (seul paramètre à
changer) → `port_scan` (ports Metasploitable) → `fingerprint` → `vuln_scan`
(bannières + empreintes fusionnées) → `exploit_auto` (l'index local fournit
`exploits/vsftpd-backdoor.sh`, qui arme la backdoor `vsftpd 2.3.4` → bind shell
root `:6200`) → `exploit_run` → `shell_rev` (`6200`, `reconnexions` élevées le
temps que l'exploit s'exécute) → `terminal` + `script_shell` (`id`,
`uname -a`…) → `sortie`. Pensée pour une cible **distante** (autre PC/VM) :
`shell_rev` est une connexion sortante, aucun port à publier.

Le nœud **`sortie`** est un nœud virtuel (pas de sous-processus) : son entrée
`resultats` accepte n'importe quel type (`Any`). À l'exécution, le moteur
fusionne les JSON des amonts connectés dans un manifeste
`{"tool":"sortie","nom":…,"entrees":{"<amont>":{…}}}` téléchargeable depuis
l'IHM ou l'API.

Le param `type` d'une variable est une métadonnée propagée dans son JSON de
sortie (`{"value":…,"type":…}`) et affichée dans le titre du nœud.

Règles de validation (`tp_proto::validate`, appliquées par le moteur **et**
l'IHM) : ports existants, types compatibles (`Any` accepte tout sauf
`Session`), une seule entrée alimentée par port, **pas de cycle**, pas de
`for_each` imbriqué, chaque groupe d'entrées requis satisfait (connexion *ou*
paramètre fixe).

## 5. Protocole d'événements (NDJSON)

Chaque outil émet sur `--events -` (stdout) des événements JSON, un par ligne :
`start`, `progress`, `hit`, `log`, `ready`, `done`, `error`. `ready` signale un
service disponible (socket ouverte) **avant** la fin du nœud : il débloque les
dépendants des nœuds de session. Le moteur relaie en `EngineEvent`
(`RunStarted`, `NodeStarted`, `NodeEvent`, `NodeFinished`, `RunFinished`,
`TermOut`) sur le bus, puis vers l'IHM via WebSocket. `TermOut` transporte la
sortie brute d'une session shell vers les terminaux. Le client peut envoyer sur
`/ws` une commande `{"type":"term_in","run_id":…,"node_id":…,"data":…}` — l'entrée
clavier d'un terminal, routée vers la socket de la session amont. Les résultats
sont aussi écrits en fichiers `.json` par nœud et par run (`data/runs/<id>/`).

## 6. API du moteur (`tp-engine`)

| Méthode / route                        | Rôle                                |
|----------------------------------------|-------------------------------------|
| `GET  /api/specs`                      | specs des types de nœuds            |
| `GET|POST /api/pipelines`, `GET|DELETE /api/pipelines/{nom}` | CRUD pipelines (validation côté serveur) |
| `POST /api/runs`                       | lance `{ name }` ou `{ pipeline }`  |
| `GET  /api/runs`, `GET /api/runs/{id}` | état des exécutions                 |
| `POST /api/runs/{id}/stop`             | arrêt propre                        |
| `POST /api/nodes/{run}/{node}/pause` `…/resume` | pause/reprise d'un nœud |
| `GET  /api/runs/{id}/files/{node}?ext=json|txt` | télécharge l'artefact d'un nœud (Content-Disposition attachment) |
| `GET  /api/wordlists`                  | liste les wordlists du répertoire `--wordlists` |
| `POST /api/wordlists`                  | crée/téléverse une wordlist `{nom, contenu}` |
| `GET|PUT|DELETE /api/wordlists/{nom}`  | lit / édite / supprime une wordlist |
| `GET  /api/exploits`                   | liste les exploits du répertoire `--exploits` |
| `GET|PUT|DELETE /api/exploits/{nom}`   | lit / édite / supprime un exploit |
| `GET  /ws`                             | flux temps réel des `EngineEvent` + commandes entrantes (`term_in`) |

## 7. IHM — éditeur de graphes

- Palette de nœuds **avec recherche** (filtre en direct par nom/type,
  insensible à la casse et aux accents ; `/` pour la focuser, `Échap` pour la
  vider) et **catégories repliables** (*Outils*, *Flux*, *Shell* — ouvertes
  automatiquement pendant la recherche, état mémorisé) ; la liste défile, la
  **légende des types reste épinglée en bas** ; nœuds **déplaçables** par
  glisser-déposer sur un canvas avec pan et zoom molette.
- **Ports d'entrée/sortie visibles et distingués** : entrées rondes, sorties
  carrées, couleur par type de données (texte, hôtes, ports, chemins, any,
  session) avec légende épinglée dans la palette ; tirer une sortie vers une
  entrée crée l'arête :
  pendant le drag, le port visé est surligné (vert = compatible, rouge =
  refusé) et l'accrochage se fait au relâchement par hit-testing
  (`element_from_point`, le pointeur restant capturé par le canvas) ;
  clic droit sur une entrée = déconnexion.
- **Variables fixes** éditées dans le panneau propriétés (IP, CIDR,
  sous-domaines, ports, codes…) ; le nœud `variable` a une liste
  déroulante `type`. Les paramètres **wordlist** (`fuzzing_http`,
  `hash_crack`, `dns_enum`, `brute_force`) sont une **liste déroulante**
  des wordlists enregistrées — pas de chemin libre — avec boutons
  *⬆ téléverser* un fichier, *✏ éditer* (zone de texte inline) et
  *🗑 supprimer*, adossés à `/api/wordlists`.
- **Nœud sortie** : une fois branché et la pipeline exécutée, son panneau
  propriétés affiche le manifeste JSON fusionné **formaté et colorié**
  (clés/chaînes/nombres/littéraux) avec un lien *⬇ Télécharger le JSON*.
- Exécution : bouton ▶ valide le graphe puis `POST /api/runs` ; statuts colorés
  par nœud (dont **`skipped`** grisé pour les branches désactivées par une
  `condition`), barres de progression, pause / reprise par nœud.
- **Édition** : annuler/rétablir (`Ctrl+Z` / `Ctrl+Y`, snapshots de la
  pipeline), copier/coller de nœud (`Ctrl+C` / `Ctrl+V`, nouvel id, position
  décalée), suppression (`Suppr`), déplacement aux flèches, sauvegarde
  `Ctrl+S` — les raccourcis sont ignorés dans les champs de saisie.
- **Journaux** : un journal *global* (tous les événements) et un journal *par
  nœud* (stdout/stderr/événements de ce nœud uniquement), sélectionné via la
  liste du panneau journal — sélectionner un nœud bascule automatiquement sur
  son journal.
- **Panneau terminal** en bas de page, visible dès qu'un nœud `terminal` est
  connecté à une session : un **onglet par terminal**, sortie brute du shell
  en continu, champ de saisie (Entrée = envoi, echo local `$ cmd`) relayé au
  moteur en `term_in` sur la WebSocket.
- Paramètres `TextArea` (commandes du `script_shell`) rendus en zone de texte
  multiligne dans les propriétés.

## 8. Déploiement conteneurisé

```bash
docker compose up --build   # → http://localhost:8080
```

| Service  | Image (multi-stage)                                   | Rôle |
|----------|--------------------------------------------------------|------|
| `engine` | `rust:slim` → `debian-slim` + `iputils-ping`, cap `NET_RAW` | moteur + les 9 binaires outils dans `/opt/tp/bin` |
| `ihm`    | `rust:slim` + trunk + target wasm32 → `nginx`           | compile le WASM, sert l'IHM, proxy `/api` + `/ws` vers `engine` |

Le volume `tp-data` persiste pipelines, runs et fichiers de résultats.

> **Wordlists** : `./wordlists` est monté en **lecture/écriture** sur
> `/wordlists` — il contient `mots.txt` (chemins web), `sous-domaines.txt`,
> `users.txt` et `mdp.txt`. Ajoutez vos listes dans ce répertoire ou via le
> bouton ⬆ des paramètres wordlist dans l'IHM (`/api/wordlists`) ; elles sont
> partagées entre l'hôte et le conteneur et survivent aux rebuilds.

> **Sessions shell** : `shell_rev` ouvre une connexion sortante vers `ip:port` —
> une cible externe fonctionne directement (NAT Docker). `nc_listen` fait
> l'inverse : il écoute dans le conteneur moteur — pour qu'un shell distant
> **entrant** l'atteigne, publier le port (`ports: - "4444:4444"`) et pointer
> le shell vers l'hôte Docker. Un nœud `victime` en mode `bind` écoute
> **dans le conteneur moteur** : joignable par `shell_rev` via `127.0.0.1`.

## 9. Exigences de test

**Lancer les tests unitaires avant de valider chaque portion de code.**

```bash
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace        # ~110 tests : proto, common, 9 outils, engine, ihm
cargo check -p ihm --target wasm32-unknown-unknown
```

- `tp_proto` : sérialisation, validation, tri topo, refus de cycle, refus de
  `for_each` imbriqué, prédicats `extraire_champ`/`eval_pred`/`filtrer`,
  validité des pipelines d'exemple.
- `tp_common` : pool de workers, pause/stop, progression, expansion CIDR.
- `port_scan` : listener TCP local (`127.0.0.1`), grab de bannière, lecture
  tolérante des items `foreach` — **pas de réseau externe**.
- `ping_sweep` : ping réel sur `127.0.0.1`.
- `fuzzing_http` : mini-serveur HTTP local (200/301/404 + filtrage).
- `shell_tp04` : echo via bind shell local, retry de connexion.
- `hash_crack` : MD5/SHA cassés avec wordlist temporaire.
- `dns_enum` : parsing de wordlist, format `SweepFile` de sortie.
- `brute_force` : serveurs FTP et HTTP factices en local.
- `web_crawler` : extraction/normalisation de liens (relatifs, `//`, même
  origine, fragments retirés).
- `fingerprint` : `sonder` contre un serveur HTTP factice (status, `Server`,
  `<title>`).
- `engine` : exécution d'une pipeline avec **faux binaires** (scripts POSIX),
  pipeline virtuelle `variable → sortie` (manifeste fusionné), propagation des
  échecs sans deadlock, **région `for_each`** (une instance par item,
  `collecte` de fusion), cascade `skipped` depuis `condition`, pipeline shell
  (`shell_rev` + `terminal` + `script_shell` contre un listener TCP d'echo),
  session **entrante** `nc_listen` (bind → client TCP → `ready`/`TermOut`/
  `TermIn`/stop), validant `ready`/`term_in`/`term_out`, API REST/WS dont
  endpoint de téléchargement, CRUD `/api/wordlists`.
- `ihm` : logique de graphe (connexions, ids, géométrie, `terminaux_connectes`),
  catégories + recherche palette (accents ignorés), surligneur JSON —
  testable hors wasm.

## 10. Utilisation hors conteneur (dev)

```bash
cargo build --release
cargo run -p engine -- --bind 0.0.0.0:8080 --data data --tools target/release
cd crates/ihm && trunk serve   # dev : http://localhost:8000 (proxy à régler
                               # vers le moteur ou même origine)
```

Outils utilisables seuls : `ping_sweep --subnet 192.168.1.0/24`,
`port_scan --ip <hôte> --ports web`, `fuzzing_http --url http://hôte/ -w mots.txt`,
`hash_crack --hashes <md5> -w mdp.txt -a md5`, `dns_enum --domaine <dom> -w sous-domaines.txt`,
`brute_force --cible <hôte> -s ftp -U users.txt -P mdp.txt`.

## 11. Sécurité et périmètre

- Usage **labo/TP uniquement** : scans TCP connect, ICMP, requêtes HTTP vers des
  cibles autorisées. Vérification TLS désactivée côté fuzzer pour les cibles
  auto-signées de labo.
- Les nœuds `victime`/`shell_rev`/`script_shell` ouvrent un **shell distant
  complet** : n'utiliser que sur des machines et réseaux autorisés (machines de
  TP, VMs de labo). Aucun chiffrement ni authentification sur la session TCP.
- Pas d'authentification sur l'API (réseau local de TP).
- Chaque nœud tourne en sous-processus : timeout, pause/reprise et kill propre
  gérés par le moteur ; un échec de nœud propage l'échec aux dépendants sans
  bloquer le run.
