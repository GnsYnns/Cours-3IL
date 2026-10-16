//! Point d'entrée WASM : monte l'application Leptos.

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(ihm::App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {}
