//! The Dioxus gallery of ndekoui-rs.

use dioxus::prelude::*;
// Completes the browser APIs dioxus-web asks for (see `Cargo.toml`).
use web_sys as _;

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    dioxus::launch(App);
}

/// The frame every page of the gallery goes in.
#[component]
fn App() -> Element {
    rsx! {
        div { class: "isolate min-h-screen",
            div { class: BARE_SHELL }
        }
    }
}
