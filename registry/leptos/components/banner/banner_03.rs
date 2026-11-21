use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::EclipseIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A centred line that points to a plan upgrade.
#[component]
pub fn Banner03() -> impl IntoView {
    let class = cn(&[
        "text-primary-ink rounded-sm font-medium underline underline-offset-4 hover:no-underline",
        FOCUS_RING,
    ]);
    view! {
        <div
            class="bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 w-full rounded-xl px-4 py-2.5"
        >
            <div class="flex items-center justify-center gap-3">
                <StatusOrb
                    tone=StatusOrbTone::Brand
                    size=StatusOrbSize::Sm
                    glyph=|| view! { <EclipseIcon stroke_width=2.25 /> }
                />
                <p class="text-[13px]">
                    "Get real-time updates and analytics on the Team plan"
                    {" "}
                    <span class="text-muted-foreground" aria-hidden="true">"·"</span>
                    {" "}
                    <a href="#" class=class>"Upgrade"</a>
                </p>
            </div>
        </div>
    }
}
