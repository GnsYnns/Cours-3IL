# TP Pipelines — Démarrage rapide

Plateforme de pipelines de scripts d'hacking éthique (TP00) : éditeur de
graphes façon n8n + moteur Rust conteneurisé. Usage **labo/TP uniquement**.

## Allumer l'application

```bash
cd "TP00"
docker compose up -d --build
```

Puis ouvrir **http://localhost:8080** dans le navigateur.

- `-d` : les conteneurs tournent en arrière-plan (tu peux fermer le terminal).
- `--build` : recompile les images si le code a changé (optionnel si déjà buildé).
- Pour suivre les logs : `docker compose logs -f`.

## Éteindre l'application

```bash
cd "TP00"
docker compose down        # arrête et supprime les conteneurs
```

Le volume `tp-data` (pipelines sauvegardées, runs, artefacts) **survit** à
`down`. Pour tout effacer y compris les données :

```bash
docker compose down -v     # /!\ supprime aussi le volume tp-data
```

> Astuce : `docker compose stop` suffit pour une pause sans supprimer les
> conteneurs (`docker compose start` pour reprendre).

## Commandes utiles

```bash
docker compose ps                 # état des conteneurs
docker compose logs -f engine     # logs du moteur
docker compose logs -f ihm        # logs du frontend nginx
docker compose restart engine     # redémarrer le moteur seul
```

## Développement hors conteneur

```bash
cargo test --workspace                                  # tests
cargo run -p engine -- --bind 0.0.0.0:8080 \
    --data data --tools target/debug                  # moteur local
cd crates/ihm && trunk serve                          # IHM dev :8000
```

## Structure

| Chemin                    | Rôle                                        |
|---------------------------|---------------------------------------------|
| `crates/`                 | workspace Rust (proto, common, outils, engine, ihm) |
| `exemples/`               | pipelines d'exemple (`recon-web`, `shell-lab`, `metasploitable-shell`, `cewl-fuzz`, `brute-login-php`, `recon-php-lounge`) |
| `wordlists/`              | fichiers montés dans le moteur → `/wordlists/…` |
| `exploits/`               | scripts d'exploit montés → `/exploits/…` |
| `docker/`                 | Dockerfiles + conf nginx                    |
| `Instructions.md`         | cahier des charges complet                  |

**Rappel** : les chemins de fichiers dans les paramètres des nœuds sont résolus
dans le conteneur moteur. Wordlists : déposer dans `./wordlists/` **ou** les
téléverser/éditer/supprimer directement depuis le paramètre wordlist d'un nœud
(liste déroulante + boutons ⬆ ✏ 🗑 — API `/api/wordlists`). Même chose pour
les exploits dans `./exploits/` (API `/api/exploits`).

**Test de bout en bout** : importer `exemples/metasploitable-shell.json`,
changer l'IP dans le nœud `variable` vers votre VM Metasploitable, lancer —
la chaîne fait scan → fingerprint → détection de vulns → recherche +
exécution d'exploit (backdoor vsftpd → bind shell `:6200`) → `shell_rev` →
terminal et script shell. Aucun port à publier : `shell_rev` se connecte
vers l'extérieur.

**Wordlists générées** : `wordlist_web` (crawl → mots, type CeWL) et
`wordlist_profil` (profil → candidats, type CUPP) produisent un port
`wordlist` chaînable vers le port `mots` de `brute_force`, `hash_crack`,
`fuzzing_http` et `dns_enum` — qui prime alors sur le fichier wordlist.
`brute_force` sait attaquer un formulaire POST (`service` = `http-form`,
succès = redirection 3xx ou marqueur). Voir `exemples/cewl-fuzz.json` et
`exemples/brute-login-php.json`.
