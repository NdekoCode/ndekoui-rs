//! The page for an address the gallery does not know, as `app/not-found.tsx`
//! words it. The gallery's catalogue is its home page, so ndekoui's two
//! links, to the components and to the home page, become one.

use leptos::prelude::*;

use crate::components::ui::button::Button;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <main class="mx-auto w-full max-w-6xl px-4 py-8 md:px-6 md:py-10">
            <section class="mx-auto flex max-w-md flex-col items-center gap-4 py-24 text-center">
                <span class="keycap-3d text-muted-foreground flex h-8 items-center rounded-md px-2.5 font-mono text-xs font-medium">
                    "404"
                </span>
                <h1 class="text-2xl font-semibold text-balance">"This page does not exist"</h1>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "The link may be old, or the item moved to another category. The catalogue lists everything that is published."
                </p>
                <div class="flex flex-wrap justify-center gap-2">
                    <Button href="/">"Browse the catalogue"</Button>
                </div>
            </section>
        </main>
    }
}
