//! The Leptos gallery of ndekoui-rs.

mod components;
mod site;

use leptos::prelude::*;

use crate::site::not_found::NotFound;
use crate::site::theme::provide_theme;

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// Every address shows the page that says it does not exist, until the
/// gallery has pages of its own.
#[component]
fn App() -> impl IntoView {
    provide_theme();
    view! {
        <div class="isolate min-h-screen">
            <div class=BARE_SHELL>
                <NotFound />
            </div>
        </div>
    }
}
