//! The page of the Tauri app: Leptos in the window, with Tailwind 4 and the
//! ndekoui theme.

use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <main class="flex min-h-dvh flex-col items-center justify-center gap-2 p-6 text-center">
            <h1 class="text-2xl font-semibold text-balance sm:text-3xl">
                "Ready for ndekoui components"
            </h1>
            <p class="text-muted-foreground text-[13px] text-pretty">
                "Add one with "
                <code class="text-foreground font-mono">"cargo ndekoui add button"</code>
            </p>
        </main>
    }
}
