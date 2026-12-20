//! `app/docs/text-scramble/text-scramble-custom-char-duration.tsx` of ndekoui.

use crate::components::core::text_scramble::TextScramble;
use leptos::prelude::*;

#[component]
pub fn TextScrambleCustomCharacterDuration() -> impl IntoView {
    view! {
    <TextScramble text="Syncing your workspace..." class="text-foreground font-mono text-sm" duration=1.2 character_set=". " />
        }
}
