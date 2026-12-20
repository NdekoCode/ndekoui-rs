//! The page, a card and the colours a theme is judged by: the fill with its
//! text, and brand text, as `theme-miniature.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn ThemeMiniature(
    /// The `data-theme` scope whose colours it wears.
    scope: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&["bg-background flex h-14 items-end rounded-lg p-1.5", class]);
    view! {
        <span aria-hidden="true" data-theme=scope class=classes>
            <span class="bg-card flex w-full items-center gap-2 rounded-md px-2 py-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.06)]">
                <span class="bg-primary text-primary-foreground rounded-full px-2 text-[11px] leading-4 font-semibold">
                    "Aa"
                </span>
                <span class="text-primary-ink text-xs font-medium">"Link"</span>
            </span>
        </span>
    }
}
