//! The two beams of ndekoui's Border Beam page, as
//! `app/docs/border-beam/border-beam-pair.tsx` draws them.

use leptos::prelude::*;

use crate::components::core::border_beam::BorderBeam;

#[component]
pub fn BorderBeamPair() -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border relative w-full max-w-md rounded-2xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <p class="text-muted-foreground text-xs">"Drafting a reply"</p>
            <div class="mt-3 flex flex-col gap-2" aria-hidden="true">
                <span class="bg-foreground/10 h-2 w-11/12 rounded-full"></span>
                <span class="bg-foreground/10 h-2 w-4/5 rounded-full"></span>
                <span class="bg-foreground/10 h-2 w-2/3 rounded-full"></span>
            </div>
            <BorderBeam count=2 length=0.18 duration=8.0 width=1.0 reverse=true />
        </div>
    }
}
