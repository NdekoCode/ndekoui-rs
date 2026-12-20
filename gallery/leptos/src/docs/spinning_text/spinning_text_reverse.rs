//! `app/docs/spinning-text/spinning-text-reverse.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::UsersIcon;

use crate::components::core::spinning_text::SpinningText;

const COHORT: &str = "Spring cohort";

const SEATS_LEFT: &str = "12";

#[component]
pub fn SpinningTextReverse() -> impl IntoView {
    let text = format!("{COHORT} • {SEATS_LEFT} seats left • ");

    view! {
        <div class="grid size-40 place-items-center">
            <SpinningText text=text reverse=true duration=16.0 radius=6.5 font_size=0.8 class="text-muted-foreground col-start-1 row-start-1 font-medium" />
            <span class="gem-plate col-start-1 row-start-1 grid size-14 place-items-center rounded-full [--gem:var(--primary)]">
                <UsersIcon class="size-6" />
            </span>
        </div>
    }
}
