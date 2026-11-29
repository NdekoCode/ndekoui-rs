use leptos::prelude::*;
use ndekoui_leptos::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;

const TRACK: &str = concat!(
    "relative inline-flex h-6 w-10 shrink-0 cursor-pointer items-center rounded-full bg-card hairline-ring ring-foreground/30 outline-none transition-[background-color,box-shadow] duration-200 ",
    "data-checked:bg-primary data-checked:ring-(--ring-color) [--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))] ",
    "focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:data-checked:ring-ring/25 ",
    "data-disabled:cursor-not-allowed data-disabled:opacity-50",
);

const THUMB: &str = concat!(
    "pointer-events-none absolute top-1/2 left-0 block size-5 -translate-y-1/2 translate-x-0.5 scale-60 rounded-full bg-foreground/45 ",
    "transition-[translate,scale,background-color] duration-200 ease-(--ease-out-strong) ",
    "data-checked:translate-x-4.5 data-checked:scale-100 data-checked:bg-white",
);

/// A small grey thumb that grows and turns white as the track fills, in the
/// Material 3 manner.
#[component]
pub fn Switch07() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="inline-flex items-center gap-2">
            <SwitchRootPrimitive id=id.clone() class=TRACK>
                <SwitchThumbPrimitive class=THUMB />
            </SwitchRootPrimitive>
            <Label attr:r#for=id.clone() class="sr-only">"Show week numbers"</Label>
        </div>
    }
}
