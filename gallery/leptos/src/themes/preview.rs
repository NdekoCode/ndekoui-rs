//! Live components on a surface that wears a theme, as `theme-preview.tsx`
//! draws them. They are drawn once: a new scope changes the custom
//! properties above them, and nothing is mounted again.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::preview_chart::PreviewChart;
use super::preview_parts::{PreviewButtons, PreviewComposer, PreviewSide, PreviewSwitch};
use crate::site::theme_switch::ThemeSwitch;

#[component]
pub fn ThemePreview(
    /// The `data-theme` scope that recolours the surface. Nothing else on
    /// the page changes colour.
    #[prop(into)]
    scope: Signal<&'static str>,
    #[prop(into)] name: Signal<&'static str>,
    class: &'static str,
) -> impl IntoView {
    let classes = cn(&[
        "bg-foreground/[0.025] flex flex-col rounded-2xl p-1.5",
        class,
    ]);
    view! {
        <section aria-labelledby="themes-preview-title" class=classes>
            <header class="flex items-center gap-3 py-1.5 ps-3 pe-0.5">
                <div class="flex min-w-0 flex-1 flex-col">
                    <h2 id="themes-preview-title" class="truncate text-[13px] font-medium">
                        "Preview"
                    </h2>
                    <p class="text-muted-foreground truncate font-mono text-[11px]">{name}</p>
                </div>
                <ThemeSwitch />
            </header>
            <div
                data-theme=scope
                class="bg-background text-foreground hairline-ring ring-border rounded-[calc(var(--radius-2xl)-0.375rem)] p-4 sm:p-5"
            >
                <div class="@container/scene flex flex-col gap-4">
                    <PreviewComposer />
                    <PreviewButtons />
                    <PreviewSwitch />
                    <div class="grid gap-4 @md/scene:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
                        <PreviewChart />
                        <PreviewSide />
                    </div>
                </div>
            </div>
        </section>
    }
}
