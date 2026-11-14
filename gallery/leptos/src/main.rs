//! The Leptos gallery of ndekoui-rs.

use leptos::prelude::*;

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// The frame every page of the gallery goes in.
#[component]
fn App() -> impl IntoView {
    view! {
        <div class="isolate min-h-screen">
            <div class=BARE_SHELL></div>
        </div>
    }
}
