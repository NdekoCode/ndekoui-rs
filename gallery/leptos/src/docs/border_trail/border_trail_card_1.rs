//! The loading card of ndekoui's Border Trail page, as
//! `app/docs/border-trail/border-trail-card-1.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::border_trail::BorderTrail;

const SKELETON_WIDTHS: [&str; 5] = ["w-4", "w-10", "w-12", "w-12", "w-12"];

const TRAIL_STYLE: &str =
    "box-shadow:0 0 32px 12px color-mix(in oklab, var(--foreground) 10%, transparent)";

fn line_of(width: &'static str) -> impl IntoView {
    let line_class = cn(&["bg-foreground/15 h-1 rounded-full", width]);
    view! { <div class=line_class></div> }
}

#[component]
pub fn BorderTrailCard1() -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border relative flex h-[200px] w-[300px] flex-col items-center justify-center rounded-xl px-5 py-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <BorderTrail class="bg-foreground/40" style=TRAIL_STYLE size=100.0 />
            <div
                class="flex h-full animate-pulse flex-col items-start justify-center space-y-2"
                role="status"
                aria-label="Loading the weekly report"
            >
                {SKELETON_WIDTHS.map(line_of).collect_view()}
            </div>
        </div>
    }
}
