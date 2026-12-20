//! `app/docs/text-scramble/text-scramble-basic.tsx` of ndekoui.

use crate::components::core::text_scramble::TextScramble;
use leptos::prelude::*;

#[component]
pub fn TextScrambleBasic() -> impl IntoView {
    view! {
    <TextScramble text="Booking confirmed" class="text-foreground font-mono text-sm uppercase" />
        }
}
