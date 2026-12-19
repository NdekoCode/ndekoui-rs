//! The page for an address the gallery does not know, as `app/not-found.tsx`
//! draws it in the site's frame.

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::site::site_shell::SiteShell;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <SiteShell>
            <section class="mx-auto flex max-w-md flex-col items-center gap-4 py-24 text-center">
                <span class="keycap-3d text-muted-foreground flex h-8 items-center rounded-md px-2.5 font-mono text-xs font-medium">
                    "404"
                </span>
                <h1 class="text-2xl font-semibold text-balance">"This page does not exist"</h1>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "The link may be old, or the item moved to another category. The catalogue lists everything that is published."
                </p>
                <div class="flex flex-wrap justify-center gap-2">
                    <Button href="/components">"Browse components"</Button>
                    <Button variant=ButtonVariant::Outline href="/">
                        "Go to the home page"
                    </Button>
                </div>
            </section>
        </SiteShell>
    }
}
