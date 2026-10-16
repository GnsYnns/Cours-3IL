//! Application Leptos : éditeur de graphes de pipelines façon n8n.

use crate::api;
use crate::graph::*;
use futures::channel::mpsc::UnboundedSender;
use futures::{SinkExt, StreamExt};
use leptos::html;
use leptos::prelude::*;
use std::collections::BTreeMap;
use tp_proto::events::{ClientCmd, EngineEvent, NodeStatus, RunStatus, ToolEvent};
use tp_proto::model::*;
use wasm_bindgen::JsCast;

// ---------------------------------------------------------------------------
// État global
// ---------------------------------------------------------------------------

#[derive(Clone)]
enum DragState {
    /// Déplacement d'un nœud : offset curseur → coin du nœud (monde).
    Node { id: String, dx: f64, dy: f64 },
    /// Déplacement du canvas : position écran de départ + pan de départ.
    Pan { sx: f64, sy: f64, ox: f64, oy: f64 },
}

#[derive(Clone, Copy)]
struct AppState {
    pipeline: RwSignal<Pipeline>,
    selected: RwSignal<Option<String>>,
    drag: RwSignal<Option<DragState>>,
    /// Connexion en cours : port de sortie d'origine + position curseur (monde).
    pending: RwSignal<Option<(PortRef, f64, f64)>>,
    /// Port d'entrée survolé pendant un drag : (node, port, compatible).
    hover_port: RwSignal<Option<(String, String, bool)>>,
    /// (pan_x, pan_y, zoom) en pixels écran.
    view: RwSignal<(f64, f64, f64)>,
    statuses: RwSignal<BTreeMap<String, NodeStatus>>,
    progress: RwSignal<BTreeMap<String, (u64, u64, u64)>>,
    run_id: RwSignal<Option<String>>,
    run_status: RwSignal<Option<RunStatus>>,
    logs: RwSignal<Vec<String>>,
    /// Journaux par nœud : node_id -> lignes.
    node_logs: RwSignal<BTreeMap<String, Vec<String>>>,
    /// Journal affiché : "global" ou un node_id.
    journal_sel: RwSignal<String>,
    message: RwSignal<String>,
    nom_pipeline: RwSignal<String>,
    liste_pipelines: RwSignal<Vec<String>>,
    /// Canal d'émission vers la WebSocket (commandes client -> moteur).
    ws_tx: RwSignal<Option<UnboundedSender<String>>>,
    /// Tampons des terminaux : id nœud terminal -> chunks de sortie.
    term_bufs: RwSignal<BTreeMap<String, Vec<String>>>,
    /// Onglet terminal sélectionné.
    term_sel: RwSignal<Option<String>>,
    /// Champ de saisie du terminal actif.
    term_in: RwSignal<String>,
    /// Historique undo/redo : piles de snapshots de la pipeline.
    history: RwSignal<(Vec<Pipeline>, Vec<Pipeline>)>,
    /// Nœud copié (Ctrl+C).
    clipboard: RwSignal<Option<Node>>,
    /// Filtre de la palette.
    recherche: RwSignal<String>,
    /// Ref sur le champ de recherche (focus via '/').
    recherche_ref: NodeRef<html::Input>,
    /// Catégories de palette ouvertes (ouvertes par défaut).
    cats_ouvertes: RwSignal<std::collections::HashSet<&'static str>>,
    /// Clé du dernier champ édité ("node:param") : coalescence des
    /// snapshots undo pendant la frappe.
    edit_key: RwSignal<Option<String>>,
}

impl AppState {
    fn new() -> Self {
        Self {
            pipeline: RwSignal::new(Pipeline {
                name: "nouvelle".into(),
                nodes: vec![],
                edges: vec![],
            }),
            selected: RwSignal::new(None),
            drag: RwSignal::new(None),
            pending: RwSignal::new(None),
            hover_port: RwSignal::new(None),
            view: RwSignal::new((40.0, 40.0, 1.0)),
            statuses: RwSignal::new(BTreeMap::new()),
            progress: RwSignal::new(BTreeMap::new()),
            run_id: RwSignal::new(None),
            run_status: RwSignal::new(None),
            logs: RwSignal::new(vec![]),
            node_logs: RwSignal::new(BTreeMap::new()),
            journal_sel: RwSignal::new("global".into()),
            message: RwSignal::new(String::new()),
            nom_pipeline: RwSignal::new("nouvelle".into()),
            liste_pipelines: RwSignal::new(vec![]),
            ws_tx: RwSignal::new(None),
            term_bufs: RwSignal::new(BTreeMap::new()),
            term_sel: RwSignal::new(None),
            term_in: RwSignal::new(String::new()),
            history: RwSignal::new((Vec::new(), Vec::new())),
            clipboard: RwSignal::new(None),
            recherche: RwSignal::new(String::new()),
            recherche_ref: NodeRef::new(),
            cats_ouvertes: RwSignal::new(["Outils", "Flux", "Shell"].into_iter().collect()),
            edit_key: RwSignal::new(None),
        }
    }

    fn log(&self, msg: impl Into<String>) {
        let m = msg.into();
        self.logs.update(|v| {
            v.push(m);
            if v.len() > 500 {
                v.remove(0);
            }
        });
    }

    /// Ajoute une ligne au journal global (préfixée `[node_id]`) **et**
    /// au journal du nœud (brute).
    fn log_node(&self, node_id: &str, msg: impl Into<String>) {
        let m = msg.into();
        self.logs.update(|v| {
            v.push(format!("[{node_id}] {m}"));
            if v.len() > 500 {
                v.remove(0);
            }
        });
        self.node_logs.update(|m2| {
            let v = m2.entry(node_id.to_string()).or_default();
            v.push(m);
            if v.len() > 500 {
                v.remove(0);
            }
        });
    }

    fn info(&self, msg: impl Into<String>) {
        self.message.set(msg.into());
    }
}

// ---------------------------------------------------------------------------
// Conversion coordonnées écran -> monde
// ---------------------------------------------------------------------------

fn vers_monde(st: &AppState, sx: f64, sy: f64) -> (f64, f64) {
    let (px, py, z) = st.view.get();
    ((sx - px) / z, (sy - py) / z)
}

/// Port d'entrée sous le point écran `(cx, cy)` (hit-testing DOM).
///
/// Nécessaire parce que le drag d'une connexion capture le pointeur sur
/// `#canvas-root` : les `pointerup` des ports ne se déclenchent plus. On
/// retrouve donc la cible via `element_from_point` + `data-*`.
fn port_in_a_point(cx: f64, cy: f64) -> Option<(String, String)> {
    let el = document().element_from_point(cx as f32, cy as f32)?;
    let port = el.closest(".port.in").ok()??;
    let node = port.get_attribute("data-node")?;
    let name = port.get_attribute("data-port")?;
    Some((node, name))
}

// ---------------------------------------------------------------------------
// Historique undo/redo (snapshots de la pipeline)
// ---------------------------------------------------------------------------

/// Empile l'état courant dans undo et vide redo. Borné à 100 entrées.
fn push_undo(st: AppState) {
    let avant = st.pipeline.get_untracked();
    st.history.update(|(u, r)| {
        u.push(avant);
        if u.len() > 100 {
            u.remove(0);
        }
        r.clear();
    });
    st.edit_key.set(None);
}

/// Applique une modification de la pipeline avec snapshot undo.
fn muter(st: AppState, f: impl FnOnce(&mut Pipeline)) {
    push_undo(st);
    st.pipeline.update(f);
}

fn undo(st: AppState) {
    let cur = st.pipeline.get_untracked();
    let prev = st.history.try_update(|(u, _)| u.pop()).flatten();
    if let Some(p) = prev {
        st.history.update(|(_, r)| r.push(cur));
        st.pipeline.set(p);
    }
}

fn redo(st: AppState) {
    let cur = st.pipeline.get_untracked();
    let next = st.history.try_update(|(_, r)| r.pop()).flatten();
    if let Some(p) = next {
        st.history.update(|(u, _)| u.push(cur));
        st.pipeline.set(p);
    }
}

/// Colle le nœud copié : nouvel id, position décalée, sans arêtes.
fn coller(st: AppState) {
    if let Some(src) = st.clipboard.get() {
        muter(st, |p| {
            let mut n = src.clone();
            n.id = prochain_id(&p.nodes, n.kind);
            n.x = src.x + 24.0;
            n.y = src.y + 24.0;
            p.nodes.push(n.clone());
            st.selected.set(Some(n.id.clone()));
        });
    }
}

/// Vrai si l'événement clavier vient d'un champ éditable (input,
/// textarea, select, contenteditable) : les raccourcis pipeline sont
/// alors désactivés pour laisser le navigateur gérer le texte.
fn est_editable(ev: &web_sys::KeyboardEvent) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .map(|e| {
            let tag = e.tag_name().to_lowercase();
            matches!(tag.as_str(), "input" | "textarea" | "select")
                || e.closest("[contenteditable]").ok().flatten().is_some()
        })
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Composant racine
// ---------------------------------------------------------------------------

#[component]
pub fn App() -> impl IntoView {
    let st = AppState::new();
    provide_context(st);
    let canvas_ref: NodeRef<html::Div> = NodeRef::new();

    // Charge la liste des pipelines + ouvre la WebSocket au montage.
    leptos::task::spawn_local(refresh_pipelines(st));
    spawn_ws(st);

    // Raccourcis clavier globaux (ignorés dans les champs éditables).
    let _kb = window_event_listener(leptos::ev::keydown, move |ev| {
        if est_editable(&ev) {
            return;
        }
        let ctrl = ev.ctrl_key() || ev.meta_key();
        let key = ev.key();
        match key.as_str() {
            "Delete" | "Backspace" if !ctrl => {
                if let Some(id) = st.selected.get() {
                    muter(st, |p| supprimer_noeud(p, &id));
                    st.selected.set(None);
                }
            }
            "z" if ctrl && ev.shift_key() => {
                ev.prevent_default();
                redo(st);
            }
            "z" | "Z" if ctrl => {
                ev.prevent_default();
                undo(st);
            }
            "y" if ctrl => {
                ev.prevent_default();
                redo(st);
            }
            "s" if ctrl => {
                ev.prevent_default();
                sauver(st);
            }
            "c" if ctrl => {
                if let Some(id) = st.selected.get()
                    && let Some(n) = st.pipeline.get().nodes.iter().find(|n| n.id == id)
                {
                    st.clipboard.set(Some(n.clone()));
                    st.info(format!("nœud '{id}' copié"));
                }
            }
            "v" if ctrl => {
                ev.prevent_default();
                coller(st);
            }
            "/" => {
                ev.prevent_default();
                if let Some(i) = st.recherche_ref.get() {
                    let _ = i.focus();
                }
            }
            "Escape" => {
                if !st.recherche.get().is_empty() {
                    st.recherche.set(String::new());
                } else {
                    st.selected.set(None);
                }
            }
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" => {
                if let Some(id) = st.selected.get() {
                    let (dx, dy) = match key.as_str() {
                        "ArrowLeft" => (-16.0, 0.0),
                        "ArrowRight" => (16.0, 0.0),
                        "ArrowUp" => (0.0, -16.0),
                        _ => (0.0, 16.0),
                    };
                    muter(st, |p| {
                        if let Some(n) = p.nodes.iter_mut().find(|n| n.id == id) {
                            n.x += dx;
                            n.y += dy;
                        }
                    });
                }
            }
            _ => {}
        }
    });

    // ----- Handlers canvas -----

    let on_bg_pointerdown = {
        move |ev: web_sys::PointerEvent| {
            // Clic sur le fond (pas sur un nœud/port) -> pan.
            if let Some(el) = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                && el.closest(".node, .port, .edge").unwrap().is_some()
            {
                return;
            }
            let rect = canvas_ref.get().map(|c| c.get_bounding_client_rect());
            let (sx, sy) = (
                ev.client_x() as f64 - rect.as_ref().map(|r| r.left()).unwrap_or(0.0),
                ev.client_y() as f64 - rect.as_ref().map(|r| r.top()).unwrap_or(0.0),
            );
            let (px, py, _) = st.view.get();
            st.drag.set(Some(DragState::Pan {
                sx,
                sy,
                ox: px,
                oy: py,
            }));
            st.selected.set(None);
            if let Some(c) = canvas_ref.get() {
                let _ = c.set_pointer_capture(ev.pointer_id());
            }
        }
    };

    let on_pointermove = {
        move |ev: web_sys::PointerEvent| {
            let rect = canvas_ref.get().map(|c| c.get_bounding_client_rect());
            let (sx, sy) = (
                ev.client_x() as f64 - rect.as_ref().map(|r| r.left()).unwrap_or(0.0),
                ev.client_y() as f64 - rect.as_ref().map(|r| r.top()).unwrap_or(0.0),
            );
            // Connexion en cours : le point libre suit le curseur et le
            // port d'entrée survolé est surligné (vert = compatible).
            if let Some((src, _, _)) = st.pending.get() {
                let (wx, wy) = vers_monde(&st, sx, sy);
                st.pending.update(|p| {
                    if let Some((_, x, y)) = p.as_mut() {
                        *x = wx;
                        *y = wy;
                    }
                });
                let hp = port_in_a_point(ev.client_x() as f64, ev.client_y() as f64);
                st.hover_port.set(hp.map(|(node, port)| {
                    let ok = {
                        let p = st.pipeline.get();
                        connexion_possible(
                            &p,
                            &Edge {
                                from: src.clone(),
                                to: PortRef {
                                    node: node.clone(),
                                    port: port.clone(),
                                },
                            },
                        )
                    };
                    (node, port, ok)
                }));
            }
            let Some(d) = st.drag.get() else { return };
            match d {
                DragState::Pan {
                    sx: dsx,
                    sy: dsy,
                    ox,
                    oy,
                } => {
                    st.view.update(|v| {
                        v.0 = ox + (sx - dsx);
                        v.1 = oy + (sy - dsy);
                    });
                }
                DragState::Node { id, dx, dy } => {
                    let (wx, wy) = vers_monde(&st, sx, sy);
                    st.pipeline.update(|p| {
                        if let Some(n) = p.nodes.iter_mut().find(|n| n.id == id) {
                            n.x = wx - dx;
                            n.y = wy - dy;
                        }
                    });
                }
            }
        }
    };

    let on_pointerup = {
        move |ev: web_sys::PointerEvent| {
            // Le pointeur est capturé par le canvas : on détermine le port
            // cible par hit-testing au lieu du `pointerup` sur le port.
            if let Some((src, _, _)) = st.pending.get()
                && let Some((node, port)) =
                    port_in_a_point(ev.client_x() as f64, ev.client_y() as f64)
            {
                muter(st, |pl| {
                    let ok = connecter(
                        pl,
                        Edge {
                            from: src.clone(),
                            to: PortRef { node, port },
                        },
                    );
                    if !ok {
                        st.info("connexion refusée (type/cycle/occupée)");
                    }
                });
            }
            st.drag.set(None);
            st.pending.set(None);
            st.hover_port.set(None);
        }
    };

    let on_wheel = {
        move |ev: web_sys::WheelEvent| {
            ev.prevent_default();
            let rect = canvas_ref.get().map(|c| c.get_bounding_client_rect());
            let (sx, sy) = (
                ev.client_x() as f64 - rect.as_ref().map(|r| r.left()).unwrap_or(0.0),
                ev.client_y() as f64 - rect.as_ref().map(|r| r.top()).unwrap_or(0.0),
            );
            st.view.update(|v| {
                let nz = (v.2 * (1.0 - ev.delta_y() * 0.001)).clamp(0.3, 2.5);
                // zoom centré sur le curseur
                let wx = (sx - v.0) / v.2;
                let wy = (sy - v.1) / v.2;
                v.0 = sx - wx * nz;
                v.1 = sy - wy * nz;
                v.2 = nz;
            });
        }
    };

    view! {
        <div class="app">
            <header>
                <h1>"TP Pipelines"</h1>
                <input
                    class="nom"
                    prop:value=move || st.nom_pipeline.get()
                    on:input=move |ev| st.nom_pipeline.set(event_target_value(&ev))
                    placeholder="nom de la pipeline"
                />
                <button on:click=move |_| sauver(st)>"Sauvegarder"</button>
                <select on:change=move |ev| {
                    let v = event_target_value(&ev);
                    if !v.is_empty() { leptos::task::spawn_local(charger(st, v)); }
                }>
                    <option value="">"(charger…)"</option>
                    <For
                        each=move || st.liste_pipelines.get()
                        key=|n| n.clone()
                        let:nom
                    >
                        <option value=nom.clone()>{nom.clone()}</option>
                    </For>
                </select>
                <button class="run" on:click=move |_| lancer(st)>"▶ Exécuter"</button>
                <button class="stop" on:click=move |_| stopper(st)>"■ Stop"</button>
                <span class="msg">{move || st.message.get()}</span>
            </header>
            <div class="corps">
                <Palette />
                <div
                    class="canvas"
                    id="canvas-root"
                    node_ref=canvas_ref
                    on:pointerdown=on_bg_pointerdown
                    on:pointermove=on_pointermove
                    on:pointerup=on_pointerup
                    on:wheel=on_wheel
                >
                    <Monde />
                </div>
                <PanneauDroit />
            </div>
            <Terminaux />
        </div>
    }
}

// ---------------------------------------------------------------------------
// Panneau terminal en bas : un onglet par nœud `terminal` connecté
// ---------------------------------------------------------------------------

#[component]
fn Terminaux() -> impl IntoView {
    let st = expect_context::<AppState>();

    // (id_terminal, libellé, id_session) des terminaux branchés.
    let tabs = move || terminaux_connectes(&st.pipeline.get());

    // Sélection par défaut : le premier onglet disponible. Ne jamais
    // `set` la même valeur : un set notifie même sans changement et
    // l'effect tournerait en boucle infinie.
    Effect::new(move |_| {
        let ts = tabs();
        let sel = st.term_sel.get();
        let sel_valide = sel
            .as_ref()
            .is_some_and(|s| ts.iter().any(|(id, _, _)| id == s));
        if sel_valide {
            return;
        }
        let nouveau = ts.first().map(|(id, _, _)| id.clone());
        if sel != nouveau {
            st.term_sel.set(nouveau);
        }
    });

    // Envoi de la saisie vers la session amont du terminal sélectionné.
    let envoyer = move || {
        let (Some(r), Some(sel), Some(tx)) = (st.run_id.get(), st.term_sel.get(), st.ws_tx.get())
        else {
            return;
        };
        let data = st.term_in.get();
        if data.is_empty() {
            return;
        }
        let cmd = ClientCmd::TermIn {
            run_id: r,
            node_id: sel.clone(),
            data: format!("{data}\n"),
        };
        if let Ok(t) = serde_json::to_string(&cmd) {
            let _ = tx.unbounded_send(t);
        }
        // Echo local : la commande tapée reste visible.
        st.term_bufs.update(|m| {
            m.entry(sel).or_default().push(format!("$ {data}\n"));
        });
        st.term_in.set(String::new());
    };

    view! {
        {move || {
            let ts = tabs();
            if ts.is_empty() {
                return None;
            }
            Some(view! {
                <div class="term-bas">
                    <div class="term-tabs">
                        <span class="term-titre">"Terminaux"</span>
                        {ts.iter()
                            .map(|(id, label, _)| {
                                let id = id.clone();
                                let id2 = id.clone();
                                view! {
                                    <button
                                        class=move || {
                                            if st.term_sel.get().as_deref() == Some(id2.as_str()) {
                                                "term-tab actif"
                                            } else {
                                                "term-tab"
                                            }
                                        }
                                        on:click=move |_| st.term_sel.set(Some(id.clone()))
                                    >
                                        {label.clone()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <pre class="term-vue">{move || {
                        st.term_sel
                            .get()
                            .and_then(|id| st.term_bufs.get().get(&id).cloned())
                            .unwrap_or_default()
                            .concat()
                    }}</pre>
                    <div class="term-entree">
                        <span class="prompt">"$"</span>
                        <input
                            type="text"
                            prop:value=move || st.term_in.get()
                            on:input=move |ev| st.term_in.set(event_target_value(&ev))
                            on:keydown=move |ev: web_sys::KeyboardEvent| {
                                if ev.key() == "Enter" {
                                    envoyer();
                                }
                            }
                            placeholder="commande à envoyer au shell…"
                        />
                        <button on:click=move |_| envoyer()>"Envoyer"</button>
                    </div>
                </div>
            })
        }}
    }
}

/// Une catégorie de la palette : `<details>` repliable, ouverture forcée
/// pendant la recherche. L'état est dans `cats_ouvertes` (le summary annule
/// le toggle natif pour garder la main via `prop:open`).
#[component]
fn PaletteCat(cat: &'static str) -> impl IntoView {
    let st = expect_context::<AppState>();
    view! {
        {move || {
            let q = st.recherche.get();
            let kinds: Vec<NodeKind> = NodeKind::ALL
                .iter()
                .copied()
                .filter(|k| categorie(*k) == cat && matche_recherche(*k, &q))
                .collect();
            (!kinds.is_empty()).then(|| {
                let slug = match cat {
                    "Outils" => "outils",
                    "Flux" => "flux",
                    _ => "shell",
                };
                let nb = kinds.len();
                let boutons = kinds
                    .iter()
                    .map(|k| {
                        let k = *k;
                        view! {
                            <button
                                class="pal-item"
                                on:click=move |_| {
                                    muter(st, |p| {
                                        let (px, py, z) = st.view.get_untracked();
                                        let n = nouveau_noeud(
                                            &p.nodes, k,
                                            (400.0 - px) / z, (200.0 - py) / z,
                                        );
                                        p.nodes.push(n);
                                    });
                                }
                            >
                                <i class=format!("pdot cat-{slug}")></i>
                                <span>{k.spec().label}</span>
                            </button>
                        }
                    })
                    .collect_view();
                view! {
                    <details
                        class=format!("cat cat-{slug}")
                        prop:open=move || {
                            st.cats_ouvertes.get().contains(cat)
                                || !st.recherche.get().is_empty()
                        }
                    >
                        <summary on:click=move |ev| {
                            ev.prevent_default();
                            st.cats_ouvertes.update(|s| {
                                if !s.remove(cat) {
                                    s.insert(cat);
                                }
                            });
                        }>
                            {cat}
                            <span class="cat-nb">{nb}</span>
                        </summary>
                        <div class="cat-items">{boutons}</div>
                    </details>
                }
            })
        }}
    }
}

// ---------------------------------------------------------------------------
// Palette de types de nœuds
// ---------------------------------------------------------------------------

#[component]
fn Palette() -> impl IntoView {
    let st = expect_context::<AppState>();
    view! {
        <div class="palette">
            <h3>"Nœuds"</h3>
            <input
                class="recherche"
                node_ref=st.recherche_ref
                prop:value=move || st.recherche.get()
                on:input=move |ev| st.recherche.set(event_target_value(&ev))
                placeholder="rechercher…  (/)"
            />
            <div class="cats">
                <PaletteCat cat="Outils" />
                <PaletteCat cat="Flux" />
                <PaletteCat cat="Shell" />
            </div>
            <div class="legende">
                <span class="leg-titre">"Types de ports"</span>
                {[
                    (PortType::Text, "texte"),
                    (PortType::Hotes, "hôtes"),
                    (PortType::Ports, "ports"),
                    (PortType::Chemins, "chemins"),
                    (PortType::Session, "session"),
                    (PortType::Vulns, "vulns"),
                    (PortType::Wordlist, "wordlist"),
                    (PortType::Any, "tout"),
                ]
                .iter()
                .map(|(t, l)| {
                    view! {
                        <span class="leg">
                            <i class=format!("dot t-{}", ty_nom(*t))></i>
                            {*l}
                        </span>
                    }
                })
                .collect_view()}
            </div>
            <p class="aide">
                "Glisser les nœuds • tirer un port de sortie vers une \
                 entrée pour connecter • clic droit sur une entrée pour \
                 déconnecter • molette = zoom"
            </p>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Monde (transform pan/zoom) : arêtes SVG + nœuds
// ---------------------------------------------------------------------------

#[component]
fn Monde() -> impl IntoView {
    let st = expect_context::<AppState>();

    let transforme = move || {
        let (px, py, z) = st.view.get();
        format!("translate({px}px,{py}px) scale({z})")
    };

    // Arêtes résolues en coordonnées monde.
    let aretes = move || {
        let p = st.pipeline.get();
        let node = |id: &str| p.nodes.iter().find(|n| n.id == id).cloned();
        let idx_out = |n: &Node, port: &str| {
            n.kind
                .spec()
                .outputs
                .iter()
                .position(|x| x.name == port)
                .unwrap_or(0)
        };
        let idx_in = |n: &Node, port: &str| {
            n.kind
                .spec()
                .inputs
                .iter()
                .position(|x| x.name == port)
                .unwrap_or(0)
        };
        p.edges
            .iter()
            .filter_map(|e| {
                let (s, d) = (node(&e.from.node)?, node(&e.to.node)?);
                let (x1, y1) = pos_port_out(&s, idx_out(&s, &e.from.port));
                let (x2, y2) = pos_port_in(&d, idx_in(&d, &e.to.port));
                Some((
                    chemin_bezier(x1, y1, x2, y2),
                    e.from.node.clone(),
                    e.to.node.clone(),
                ))
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="monde" style:transform=transforme>
            <svg class="svg-aretes">
                {move || {
                    aretes()
                        .into_iter()
                        .map(|(d, f, t)| {
                            view! {
                                <path class="edge" d=d data-from=f data-to=t />
                            }
                        })
                        .collect_view()
                }}
                {move || {
                    st.pending.get().map(|(src, x2, y2)| {
                        let p = st.pipeline.get();
                        let res = p.nodes.iter().find(|n| n.id == src.node).map(|n| {
                            let i = n.kind.spec().outputs
                                .iter().position(|x| x.name == src.port).unwrap_or(0);
                            let (x1, y1) = pos_port_out(n, i);
                            chemin_bezier(x1, y1, x2, y2)
                        });
                        res.map(|d| view! { <path class="edge pending" d=d /> })
                    })
                }}
            </svg>
            <For
                each=move || st.pipeline.get().nodes
                key=|n| n.id.clone()
                let:n
            >
                <NoeudView n=n />
            </For>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Un nœud
// ---------------------------------------------------------------------------

/// Position courante (monde) d'un nœud.
fn pos_noeud(st: AppState, id: &str) -> (f64, f64) {
    st.pipeline
        .get()
        .nodes
        .iter()
        .find(|x| x.id == id)
        .map(|x| (x.x, x.y))
        .unwrap_or((0.0, 0.0))
}

#[component]
fn NoeudView(n: Node) -> impl IntoView {
    let st = expect_context::<AppState>();
    let spec = n.kind.spec();
    let id = n.id.clone();
    let inputs: Vec<(String, PortType)> = spec
        .inputs
        .iter()
        .map(|p| (p.name.to_string(), p.ty))
        .collect();
    let outputs: Vec<(String, PortType)> = spec
        .outputs
        .iter()
        .map(|p| (p.name.to_string(), p.ty))
        .collect();
    let hauteur = hauteur_noeud(&n);

    // Statut réactif
    let classe = {
        let id = n.id.clone();
        move || {
            let mut c = String::from("node");
            if st.selected.get().as_deref() == Some(id.as_str()) {
                c.push_str(" selected");
            }
            if let Some(s) = st.statuses.get().get(&id) {
                c.push_str(match s {
                    NodeStatus::Running => " st-run",
                    NodeStatus::Done => " st-done",
                    NodeStatus::Failed => " st-fail",
                    NodeStatus::Paused => " st-pause",
                    NodeStatus::Stopped => " st-stop",
                    NodeStatus::Skipped => " st-skip",
                    NodeStatus::Pending => "",
                });
            }
            c
        }
    };

    let on_titre_down = {
        let id = n.id.clone();
        move |ev: web_sys::PointerEvent| {
            ev.stop_propagation();
            st.selected.set(Some(id.clone()));
            // Le journal bascule sur celui du nœud sélectionné.
            st.journal_sel.set(id.clone());
            // Snapshot avant le drag (une entrée undo par déplacement).
            push_undo(st);
            // offset curseur -> coin du nœud (en monde)
            let (cx, cy) = (ev.client_x() as f64, ev.client_y() as f64);
            let (px, py, z) = st.view.get();
            let rect = document()
                .get_element_by_id("canvas-root")
                .map(|e| e.get_bounding_client_rect());
            let (sx, sy) = (
                cx - rect.as_ref().map(|r| r.left()).unwrap_or(0.0),
                cy - rect.as_ref().map(|r| r.top()).unwrap_or(0.0),
            );
            let (wx, wy) = ((sx - px) / z, (sy - py) / z);
            let (nx, ny) = pos_noeud(st, &id);
            st.drag.set(Some(DragState::Node {
                id: id.clone(),
                dx: wx - nx,
                dy: wy - ny,
            }));
            if let Some(c) = document().get_element_by_id("canvas-root") {
                let _ = c.set_pointer_capture(ev.pointer_id());
            }
        }
    };

    view! {
        <div
            class=classe
            style:left={
                let id = n.id.clone();
                move || format!("{}px", pos_noeud(st, &id).0)
            }
            style:top={
                let id = n.id.clone();
                move || format!("{}px", pos_noeud(st, &id).1)
            }
            style:width=format!("{NODE_W}px")
            style:height=format!("{hauteur}px")
        >
            <div class="titre" on:pointerdown=on_titre_down>
                <span class="kind">{spec.label}</span>
                {if n.kind == NodeKind::Variable {
                    let id2 = id.clone();
                    Some(view! {
                        <span class="vtype">{move || {
                            st.pipeline.get()
                                .nodes.iter()
                                .find(|x| x.id == id2)
                                .and_then(|x| x.params.get("type").cloned())
                                .unwrap_or_default()
                        }}</span>
                    })
                } else {
                    None
                }}
                <span class="nid">{id.clone()}</span>
            </div>
            <div class="ports">
                <div class="col in">
                    {inputs
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            let id = n.id.clone();
                            let pname = p.0.clone();
                            let pname2 = p.0.clone();
                            let classe_port = format!("port in t-{}", ty_nom(p.1));
                            view! {
                                <div class="prow" style:top=format!("{}px", i as f64 * PORT_ROW)>
                                    <span
                                        class=classe_port
                                        data-node=id.clone()
                                        data-port=pname.clone()
                                        title=format!("entrée {pname}")
                                        class:cible-ok={
                                            let id = id.clone();
                                            let pname = pname.clone();
                                            move || matches!(
                                                st.hover_port.get(),
                                                Some((n, p, true)) if n == id && p == pname
                                            )
                                        }
                                        class:cible-ko={
                                            let id = id.clone();
                                            let pname = pname.clone();
                                            move || matches!(
                                                st.hover_port.get(),
                                                Some((n, p, false)) if n == id && p == pname
                                            )
                                        }
                                        on:pointerup={
                                            let id = id.clone();
                                            let pname = pname.clone();
                                            move |ev: web_sys::PointerEvent| {
                                                ev.stop_propagation();
                                                if let Some((src, _, _)) = st.pending.get() {
                                                    muter(st, |pl| {
                                                        let ok = connecter(pl, Edge {
                                                            from: src.clone(),
                                                            to: PortRef {
                                                                node: id.clone(),
                                                                port: pname.clone(),
                                                            },
                                                        });
                                                        if !ok {
                                                            st.info("connexion refusée (type/cycle/occupée)");
                                                        }
                                                    });
                                                }
                                                st.pending.set(None);
                                            }
                                        }
                                        on:contextmenu={
                                            let id = id.clone();
                                            move |ev: web_sys::MouseEvent| {
                                                ev.prevent_default();
                                                muter(st, |pl| {
                                                    deconnecter(pl, &id, &pname2);
                                                });
                                            }
                                        }
                                    ></span>
                                    <span class="pname">{p.0.clone()}</span>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="col out">
                    {outputs
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            let id = n.id.clone();
                            let pname = p.0.clone();
                            let classe_port = format!("port out t-{}", ty_nom(p.1));
                            view! {
                                <div class="prow out" style:top=format!("{}px", i as f64 * PORT_ROW)>
                                    <span class="pname">{p.0.clone()}</span>
                                    <span
                                        class=classe_port
                                        data-node=id.clone()
                                        data-port=pname.clone()
                                        title=format!("sortie {pname}")
                                        on:pointerdown={
                                            let id = id.clone();
                                            move |ev: web_sys::PointerEvent| {
                                                ev.stop_propagation();
                                                ev.prevent_default();
                                                let n_ = st.pipeline.get()
                                                    .nodes.iter()
                                                    .find(|x| x.id == id).cloned();
                                                if let Some(n_) = n_ {
                                                    let idx = n_.kind.spec().outputs.iter()
                                                        .position(|x| x.name == pname)
                                                        .unwrap_or(0);
                                                    let (x, y) = pos_port_out(&n_, idx);
                                                    st.pending.set(Some((
                                                        PortRef { node: id.clone(), port: pname.clone() },
                                                        x, y,
                                                    )));
                                                }
                                                if let Some(c) = document().get_element_by_id("canvas-root") {
                                                    let _ = c.set_pointer_capture(ev.pointer_id());
                                                }
                                            }
                                        }
                                    ></span>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            {move || {
                st.progress.get().get(&id).map(|(d, t, _)| {
                    let pct = if *t > 0 { d * 100 / t } else { 0 };
                    view! {
                        <div class="pbar"><div class="fill" style:width=format!("{pct}%")></div></div>
                    }
                })
            }}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Panneau droit : propriétés + journal
// ---------------------------------------------------------------------------

#[component]
fn PanneauDroit() -> impl IntoView {
    let st = expect_context::<AppState>();

    // Manifeste JSON du nœud sortie sélectionné. Rechargé quand le run /
    // la sélection / le statut de run changent. `Some(None)` = pas de
    // fichier pour ce run, `None` = pas de sortie sélectionnée.
    let sortie_json = LocalResource::new(move || {
        let r = st.run_id.get();
        let sel = st.selected.get();
        let _statut = st.run_status.get();
        async move {
            let (Some(r), Some(sel)) = (r, sel) else {
                return None;
            };
            let p = st.pipeline.get_untracked();
            let est_sortie = p
                .nodes
                .iter()
                .any(|x| x.id == sel && x.kind == NodeKind::Sortie);
            if !est_sortie {
                return None;
            }
            Some(api::fichier_json(&r, &sel).await.ok())
        }
    });

    view! {
        <div class="droite">
            <div class="props">
                <h3>"Propriétés"</h3>
                {move || {
                    let sel = st.selected.get()?;
                    let p = st.pipeline.get();
                    let n = p.nodes.iter().find(|n| n.id == sel)?.clone();
                    let spec = n.kind.spec();
                    let st2 = st;
                    let st3 = st;
                    let id = sel.clone();
                    Some(view! {
                        <div class="props-list">
                            <div class="entete">
                                <b>{spec.label}</b>
                                <button class="suppr" on:click=move |_| {
                                    muter(st2, |pl| supprimer_noeud(pl, &id));
                                    st2.selected.set(None);
                                }>"supprimer"</button>
                            </div>
                            {spec
                                .params
                                .iter()
                                .map(|ps| {
                                    let sel = sel.clone();
                                    view! {
                                        <Champ ps=*ps st=st sel=sel />
                                    }
                                })
                                .collect_view()}
                            {let kind = n.kind;
                             let nid = n.id.clone();
                             move || {
                                // Nœud sortie : lien de téléchargement du
                                // JSON fusionné produit par le moteur.
                                if kind != NodeKind::Sortie {
                                    return None;
                                }
                                let nid = nid.clone();
                                match st.run_id.get() {
                                    Some(r) => Some(view! {
                                        <div class="dl">
                                            <a
                                                href=api::url_fichier(&r, &nid, "json")
                                                download=format!("{r}-{nid}.json")
                                            >
                                                "⬇ Télécharger le JSON"
                                            </a>
                                        </div>
                                        {move || match sortie_json.get() {
                                            None => view! {
                                                <p class="muted">"chargement…"</p>
                                            }.into_any(),
                                            Some(None) => view! {
                                                <p class="muted">
                                                    "pas de résultat pour ce run"
                                                </p>
                                            }.into_any(),
                                            Some(Some(v)) => {
                                                let src = serde_json::to_string_pretty(&v)
                                                    .unwrap_or_default();
                                                view! {
                                                    <pre class="json">{crate::hilite::highlight_json(&src)
                                                        .into_iter()
                                                        .map(|(cls, txt)| view! {
                                                            <span class=cls>{txt}</span>
                                                        })
                                                        .collect_view()}</pre>
                                                }.into_any()
                                            }
                                        }}
                                    }.into_any()),
                                    None => Some(view! {
                                        <p class="muted">
                                            "Lancez la pipeline pour obtenir un fichier."
                                        </p>
                                    }.into_any()),
                                }
                            }}
                            {move || {
                                // boutons pause/reprise si le nœud tourne
                                let idn = n.id.clone();
                                let idn2 = n.id.clone();
                                let stp = st3;
                                let stp2 = st3;
                                match st3.statuses.get().get(&n.id) {
                                    Some(NodeStatus::Running) => Some(view! {
                                        <button on:click=move |_| {
                                            if let Some(r) = stp.run_id.get() {
                                                let idn = idn.clone();
                                                leptos::task::spawn_local(async move {
                                                    let _ = api::pause_node(&r, &idn).await;
                                                });
                                            }
                                        }>"⏸ Pause nœud"</button>
                                    }.into_any()),
                                    Some(NodeStatus::Paused) => Some(view! {
                                        <button on:click=move |_| {
                                            if let Some(r) = stp2.run_id.get() {
                                                let idn = idn2.clone();
                                                leptos::task::spawn_local(async move {
                                                    let _ = api::resume_node(&r, &idn).await;
                                                });
                                            }
                                        }>"▶ Reprendre nœud"</button>
                                    }.into_any()),
                                    _ => None,
                                }
                            }}
                        </div>
                    })
                }}
            </div>
            <div class="journal">
                <h3>"Journal"</h3>
                <select
                    class="journal-sel"
                    prop:value=move || st.journal_sel.get()
                    on:change=move |ev| st.journal_sel.set(event_target_value(&ev))
                >
                    <option value="global">"global"</option>
                    {move || {
                        let mut ids: Vec<String> = st
                            .pipeline
                            .get()
                            .nodes
                            .iter()
                            .map(|n| n.id.clone())
                            .collect();
                        // Journaux de nœuds supprimés de la pipeline restent
                        // consultables.
                        for k in st.node_logs.get().keys() {
                            if !ids.contains(k) {
                                ids.push(k.clone());
                            }
                        }
                        ids.sort();
                        ids.into_iter()
                            .map(|id| {
                                view! { <option value=id.clone()>{id.clone()}</option> }
                            })
                            .collect_view()
                    }}
                </select>
                <pre>{move || {
                    match st.journal_sel.get().as_str() {
                        "global" => st.logs.get().join("\n"),
                        id => st
                            .node_logs
                            .get()
                            .get(id)
                            .cloned()
                            .unwrap_or_default()
                            .join("\n"),
                    }
                }}</pre>
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Champ de paramètre (selon ParamKind)
// ---------------------------------------------------------------------------

#[component]
fn Champ(ps: ParamSpec, st: AppState, sel: String) -> impl IntoView {
    let nom = ps.name.to_string();
    let valeur = {
        let sel = sel.clone();
        let nom = nom.clone();
        move || {
            st.pipeline
                .get()
                .nodes
                .iter()
                .find(|x| x.id == sel)
                .and_then(|x| x.params.get(&nom).cloned())
                .unwrap_or_default()
        }
    };
    let set_valeur = {
        let nom = nom.clone();
        let sel = sel.clone();
        move |v: String| {
            // Coalescence : une frappe continue dans le même champ =
            // une seule entrée undo.
            let key = format!("{sel}:{nom}");
            if st.edit_key.get() != Some(key.clone()) {
                push_undo(st);
                st.edit_key.set(Some(key));
            }
            st.pipeline.update(|p| {
                if let Some(x) = p.nodes.iter_mut().find(|x| x.id == sel) {
                    x.params.insert(nom.clone(), v);
                }
            });
        }
    };
    let controle = match ps.kind {
        ParamKind::Flag => {
            let sv = set_valeur.clone();
            let val = valeur.clone();
            view! {
                <input type="checkbox"
                    prop:checked=move || val() == "true"
                    on:change=move |ev| {
                        let c = event_target_checked(&ev);
                        sv(if c { "true".into() } else { "false".into() });
                    }
                />
            }
            .into_any()
        }
        ParamKind::Select(opts) => {
            let sv = set_valeur.clone();
            view! {
                <select on:change=move |ev| sv(event_target_value(&ev))>
                    {opts
                        .iter()
                        .map(|o| {
                            let o = *o;
                            let val = valeur.clone();
                            view! {
                                <option value=o selected=move || val() == o>{o}</option>
                            }
                        })
                        .collect_view()}
                </select>
            }
            .into_any()
        }
        ParamKind::Number => {
            let sv = set_valeur.clone();
            view! {
                <input type="number"
                    prop:value=valeur
                    on:input=move |ev| sv(event_target_value(&ev))
                />
            }
            .into_any()
        }
        ParamKind::Text => {
            let sv = set_valeur.clone();
            view! {
                <input type="text"
                    prop:value=valeur
                    on:input=move |ev| sv(event_target_value(&ev))
                />
            }
            .into_any()
        }
        ParamKind::TextArea => {
            let sv = set_valeur.clone();
            view! {
                <textarea
                    rows="6"
                    prop:value=valeur
                    on:input=move |ev| sv(event_target_value(&ev))
                ></textarea>
            }
            .into_any()
        }
        ParamKind::Wordlist => view! {
            <ChampWordlist
                st
                sel=sel.clone()
                nom=ps.name
                base="/api/wordlists"
                prefix="/wordlists/"
            />
        }
        .into_any(),
        ParamKind::Exploit => view! {
            <ChampWordlist
                st
                sel=sel.clone()
                nom=ps.name
                base="/api/exploits"
                prefix="/exploits/"
            />
        }
        .into_any(),
    };
    view! {
        <label class="champ">
            <span>{ps.label}</span>
            {controle}
        </label>
    }
}

// ---------------------------------------------------------------------------
// Champ wordlist/exploit : dropdown d'un répertoire géré + upload /
// édition / suppression via l'API (`base` = /api/wordlists ou /api/exploits,
// `prefix` = /wordlists/ ou /exploits/).
// ---------------------------------------------------------------------------

#[component]
fn ChampWordlist(
    st: AppState,
    sel: String,
    nom: &'static str,
    base: &'static str,
    prefix: &'static str,
) -> impl IntoView {
    let nom = nom.to_string();
    let valeur = {
        let sel = sel.clone();
        let nom = nom.clone();
        move || {
            st.pipeline
                .get()
                .nodes
                .iter()
                .find(|x| x.id == sel)
                .and_then(|x| x.params.get(&nom).cloned())
                .unwrap_or_default()
        }
    };
    let set_valeur = {
        let nom = nom.clone();
        move |v: String| {
            muter(st, |p| {
                if let Some(x) = p.nodes.iter_mut().find(|x| x.id == sel) {
                    x.params.insert(nom.clone(), v);
                }
            });
        }
    };
    let wls =
        LocalResource::new(move || async move { api::fichiers(base).await.unwrap_or_default() });
    // Édition en cours : Some((nom du fichier, contenu tampon)).
    let edition: RwSignal<Option<(String, String)>> = RwSignal::new(None);
    let up_ref: NodeRef<html::Input> = NodeRef::new();

    let nom_courant = {
        let valeur = valeur.clone();
        move || {
            let v = valeur();
            v.strip_prefix(prefix).map(str::to_string)
        }
    };

    view! {
        <div class="wordlist">
            {move || {
                if let Some((nom_f, contenu)) = edition.get() {
                    let tampon = RwSignal::new(contenu);
                    view! {
                        <div class="wl-edit">
                            <p class="wl-fichier">{nom_f.clone()}</p>
                            <textarea
                                rows="8"
                                prop:value=move || tampon.get()
                                on:input=move |ev| tampon.set(event_target_value(&ev))
                            ></textarea>
                            <div class="wl-btns">
                                <button on:click=move |_| {
                                    let nf = nom_f.clone();
                                    leptos::task::spawn_local(async move {
                                        match api::ecrire_fichier(base, &nf, &tampon.get_untracked())
                                            .await
                                        {
                                            Ok(()) => {
                                                st.info(format!("'{nf}' enregistrée"));
                                                wls.refetch();
                                            }
                                            Err(e) => st.info(format!("wordlist : {e}")),
                                        }
                                        edition.set(None);
                                    });
                                }>"✓ sauver"</button>
                                <button on:click=move |_| edition.set(None)>"✗ annuler"</button>
                            </div>
                        </div>
                    }
                    .into_any()
                } else {
                    let liste = wls.get().unwrap_or_default();
                    let val_now = valeur();
                    let connu = liste
                        .iter()
                        .any(|w| format!("{prefix}{}", w.nom) == val_now);
                    view! {
                        <select on:change={
                            let set_valeur = set_valeur.clone();
                            move |ev| set_valeur(event_target_value(&ev))
                        }>
                            {(!connu && !val_now.is_empty()).then(|| {
                                let v = val_now.clone();
                                view! {
                                    <option value=v.clone() selected=true disabled=true>
                                        {format!("{v} (introuvable)")}
                                    </option>
                                }
                            })}
                            {liste
                                .iter()
                                .map(|w| {
                                    let p = format!("{prefix}{}", w.nom);
                                    let lab = format!("{} ({} o)", w.nom, w.taille);
                                    let v = valeur.clone();
                                    let pc = p.clone();
                                    view! {
                                        <option value=p selected=move || v() == pc>{lab}</option>
                                    }
                                })
                                .collect_view()}
                        </select>
                        <input
                            type="file"
                            class="wl-file"
                            node_ref=up_ref
                            on:change={
                                let set_valeur = set_valeur.clone();
                                move |_| {
                                    let Some(inp) = up_ref.get() else { return };
                                    let Some(fl) = inp.files() else { return };
                                    let Some(f) = fl.get(0) else { return };
                                    let nf = f.name();
                                    let set_valeur = set_valeur.clone();
                                    leptos::task::spawn_local(async move {
                                        match wasm_bindgen_futures::JsFuture::from(f.text()).await {
                                            Ok(t) => {
                                                let txt = t.as_string().unwrap_or_default();
                                                match api::ecrire_fichier(base, &nf, &txt).await
                                                {
                                                    Ok(()) => {
                                                        st.info(format!("'{nf}' téléversé"));
                                                        set_valeur(format!("{prefix}{nf}"));
                                                        wls.refetch();
                                                    }
                                                    Err(e) => st.info(format!("upload : {e}")),
                                                }
                                            }
                                            Err(_) => {
                                                st.info("lecture du fichier impossible".to_string())
                                            }
                                        }
                                    });
                                }
                            }
                        />
                        <div class="wl-btns">
                            <button
                                title="Téléverser une wordlist"
                                on:click=move |_| {
                                    if let Some(i) = up_ref.get() { i.click(); }
                                }
                            >"⬆"</button>
                            <button
                                title="Éditer la wordlist sélectionnée"
                                on:click={
                                    let nom_courant = nom_courant.clone();
                                    move |_| {
                                        let Some(nf) = nom_courant() else {
                                            st.info("sélectionne d'abord une wordlist".to_string());
                                            return;
                                        };
                                        leptos::task::spawn_local(async move {
                                            match api::lire_fichier(base, &nf).await {
                                                Ok(c) => edition.set(Some((nf, c))),
                                                Err(e) => st.info(format!("wordlist : {e}")),
                                            }
                                        });
                                    }
                                }
                            >"✎"</button>
                            <button
                                title="Supprimer la wordlist sélectionnée"
                                on:click={
                                    let nom_courant = nom_courant.clone();
                                    let set_valeur = set_valeur.clone();
                                    move |_| {
                                        let Some(nf) = nom_courant() else {
                                            st.info("sélectionne d'abord une wordlist".to_string());
                                            return;
                                        };
                                        let ok = web_sys::window()
                                            .and_then(|w| {
                                                w.confirm_with_message(
                                                    &format!("Supprimer '{nf}' ?"),
                                                )
                                                .ok()
                                            })
                                            .unwrap_or(false);
                                        if !ok { return; }
                                        let set_valeur = set_valeur.clone();
                                        leptos::task::spawn_local(async move {
                                            match api::supprimer_fichier(base, &nf).await {
                                                Ok(()) => {
                                                    st.info(format!("'{nf}' supprimée"));
                                                    set_valeur(String::new());
                                                    wls.refetch();
                                                }
                                                Err(e) => st.info(format!("wordlist : {e}")),
                                            }
                                        });
                                    }
                                }
                            >"🗑"</button>
                        </div>
                    }
                    .into_any()
                }
            }}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Actions (REST)
// ---------------------------------------------------------------------------

fn sauver(st: AppState) {
    leptos::task::spawn_local(async move {
        let mut p = st.pipeline.get();
        p.name = st.nom_pipeline.get();
        match api::sauver_pipeline(&p).await {
            Ok(_) => {
                st.info(format!("pipeline '{}' sauvegardée", p.name));
                refresh_pipelines(st).await;
            }
            Err(e) => st.info(format!("sauvegarde refusée : {e}")),
        }
    });
}

async fn charger(st: AppState, nom: String) {
    match api::charger_pipeline(&nom).await {
        Ok(p) => {
            st.nom_pipeline.set(p.name.clone());
            push_undo(st);
            st.pipeline.set(p);
            st.statuses.set(BTreeMap::new());
            st.progress.set(BTreeMap::new());
            st.info(format!("pipeline '{nom}' chargée"));
        }
        Err(e) => st.info(format!("chargement impossible : {e}")),
    }
}

fn lancer(st: AppState) {
    let p = st.pipeline.get();
    let erreurs = erreurs_pipeline(&p);
    if !erreurs.is_empty() {
        st.info(format!("pipeline invalide : {}", erreurs.join(" ; ")));
        return;
    }
    leptos::task::spawn_local(async move {
        let mut p = p.clone();
        p.name = st.nom_pipeline.get();
        match api::lancer(&p).await {
            Ok(r) => {
                st.run_id.set(Some(r.run_id.clone()));
                st.run_status.set(Some(RunStatus::Running));
                st.statuses.set(BTreeMap::new());
                st.progress.set(BTreeMap::new());
                st.node_logs.set(BTreeMap::new());
                st.term_bufs.set(BTreeMap::new());
                st.log(format!("[run {}] démarré", r.run_id));
            }
            Err(e) => st.info(format!("lancement refusé : {e}")),
        }
    });
}

fn stopper(st: AppState) {
    if let Some(r) = st.run_id.get() {
        leptos::task::spawn_local(async move {
            let _ = api::stopper(&r).await;
        });
    }
}

async fn refresh_pipelines(st: AppState) {
    if let Ok(v) = api::liste_pipelines().await {
        st.liste_pipelines.set(v);
    }
}

// ---------------------------------------------------------------------------
// WebSocket : flux d'événements temps réel
// ---------------------------------------------------------------------------

fn spawn_ws(st: AppState) {
    leptos::task::spawn_local(async move {
        use gloo_net::websocket::Message;
        let Ok(ws) = gloo_net::websocket::futures::WebSocket::open(&api::ws_url()) else {
            st.log("[ws] connexion impossible au moteur");
            return;
        };
        // Canal d'émission : ClientCmd sérialisés -> texte WS.
        let (mut sink, mut stream) = ws.split();
        let (tx, rx) = futures::channel::mpsc::unbounded::<String>();
        st.ws_tx.set(Some(tx));
        leptos::task::spawn_local(async move {
            let mut rx = rx;
            while let Some(t) = rx.next().await {
                if sink.send(Message::Text(t)).await.is_err() {
                    break;
                }
            }
        });
        while let Some(Ok(msg)) = stream.next().await {
            let Message::Text(t) = msg else { continue };
            let Ok(ev) = serde_json::from_str::<EngineEvent>(&t) else {
                continue;
            };
            match ev {
                EngineEvent::RunStarted { run_id, pipeline } => {
                    st.log(format!("[run {run_id}] pipeline '{pipeline}' démarrée"));
                }
                EngineEvent::RunFinished { run_id, status } => {
                    st.run_status.set(Some(status));
                    st.log(format!("[run {run_id}] terminé : {status:?}"));
                }
                EngineEvent::NodeStarted { node_id, .. } => {
                    st.statuses.update(|m| {
                        m.insert(node_id.clone(), NodeStatus::Running);
                    });
                    st.log_node(&node_id, "▶ démarré");
                }
                EngineEvent::NodeFinished {
                    node_id, status, ..
                } => {
                    st.statuses.update(|m| {
                        m.insert(node_id.clone(), status);
                    });
                    if status == NodeStatus::Skipped {
                        st.log_node(&node_id, "⊘ ignoré (condition)");
                    } else {
                        st.log_node(&node_id, format!("■ terminé : {status:?}"));
                    }
                }
                EngineEvent::TermOut { node_id, data, .. } => {
                    // Route la sortie du shell vers chaque terminal branché
                    // sur son port `terminal`.
                    for (tid, _, amont) in terminaux_connectes(&st.pipeline.get_untracked()) {
                        if amont == node_id {
                            st.term_bufs.update(|m| {
                                let v = m.entry(tid.clone()).or_default();
                                v.push(data.clone());
                                // Borne le tampon (un shell bavard ne doit
                                // pas faire grossir le DOM sans fin).
                                if v.len() > 400 {
                                    v.drain(..v.len() - 400);
                                }
                            });
                        }
                    }
                }
                EngineEvent::NodeEvent { node_id, event, .. } => match event {
                    ToolEvent::Start { desc, total, .. } => {
                        st.log_node(&node_id, format!("démarré : {desc} ({total} tâches)"));
                    }
                    ToolEvent::Progress { done, total, found } => {
                        st.progress.update(|m| {
                            m.insert(node_id.clone(), (done, total, found));
                        });
                    }
                    ToolEvent::Hit { data } => {
                        st.log_node(&node_id, format!("+ {data}"));
                    }
                    ToolEvent::Log { msg, .. } => {
                        st.log_node(&node_id, msg);
                    }
                    ToolEvent::Done {
                        found,
                        ms,
                        interrupted,
                        ..
                    } => {
                        st.log_node(
                            &node_id,
                            format!(
                                "{found} résultat(s) en {ms} ms{}",
                                if interrupted { " (interrompu)" } else { "" }
                            ),
                        );
                    }
                    ToolEvent::Ready => {
                        st.log_node(&node_id, "● session prête — dépendants débloqués");
                    }
                    ToolEvent::Error { msg } => {
                        st.log_node(&node_id, format!("ERREUR : {msg}"));
                    }
                },
            }
        }
        st.log("[ws] déconnecté du moteur");
    });
}
