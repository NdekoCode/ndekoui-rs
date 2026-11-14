//! The Dioxus gallery of ndekoui-rs. Until the gallery has pages of its
//! own, every address shows ndekoui's not-found page.

mod components;
mod site;

use dioxus::prelude::*;
// Completes the browser APIs dioxus-web asks for (see `Cargo.toml`).
use web_sys as _;

use crate::site::not_found::NotFound;
use crate::site::theme::use_theme_provider;

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    dioxus::launch(App);
}

/// The not-found page, in the frame every page shares.
#[component]
fn App() -> Element {
    use_theme_provider();
    rsx! {
        div { class: "isolate min-h-screen",
            div { class: BARE_SHELL, NotFound {} }
        }
    }
}
