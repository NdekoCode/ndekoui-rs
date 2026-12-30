use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::preview_chart::PreviewChart;
use super::preview_parts::{PreviewButtons, PreviewComposer, PreviewSide, PreviewSwitch};
use crate::site::theme_switch::ThemeSwitch;
use crate::site::tray_style::{TRAY, TRAY_CORNERS};

const SCENE: &str = "bg-background text-foreground hairline-ring ring-border p-4 sm:p-5";

#[component]
pub fn ThemePreview(
    #[prop(into)] scope: Signal<&'static str>,
    #[prop(into)] name: Signal<&'static str>,
    class: &'static str,
) -> impl IntoView {
    let classes = cn(&[TRAY, "flex flex-col", class]);
    let scene_class = cn(&[TRAY_CORNERS, SCENE]);
    view! {
        <section aria-labelledby="themes-preview-title" class=classes>
            <header class="flex items-center gap-3 ps-4 pe-1 pt-1 pb-2">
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
                class=scene_class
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
