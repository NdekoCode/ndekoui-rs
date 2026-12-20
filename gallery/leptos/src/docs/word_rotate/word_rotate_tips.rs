//! The tips of ndekoui's Word rotate page, as
//! `app/docs/word-rotate/word-rotate-tips.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::LightbulbIcon;

use crate::components::core::word_rotate::{WordRotate, WordRotateDirection};

const TIPS: [&str; 4] = [
    "Press N to start a new note",
    "Drag a card to change its status",
    "Type @ to mention a teammate",
    "Press / to search every project",
];

const SPOKEN_TIPS: &str = "Tips: press N to start a new note, drag a card to change its status, type @ to mention a teammate, press / to search every project";

#[component]
pub fn WordRotateTips() -> impl IntoView {
    let tips = TIPS.map(str::to_string);

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full max-w-sm items-center gap-2.5 rounded-xl px-4 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <LightbulbIcon class="text-muted-foreground size-4 shrink-0" />
            <p class="text-muted-foreground min-w-0 text-[13px]">
                <WordRotate
                    words=tips.to_vec()
                    interval=4.0
                    direction=WordRotateDirection::Down
                    accessible_text=SPOKEN_TIPS
                />
            </p>
        </div>
    }
}
