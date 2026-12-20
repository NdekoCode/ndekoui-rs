//! `app/docs/text-roll/text-roll-basic.tsx` of ndekoui.

use crate::components::core::text_roll::TextRoll;
use leptos::prelude::*;

#[component]
pub fn TextRollBasic() -> impl IntoView {
    view! {
    <TextRoll text="ndekoui" class="text-foreground text-4xl" />
        }
}
