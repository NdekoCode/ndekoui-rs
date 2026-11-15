//! The status orb demo, as `app/kit/_demos/feedback-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const TONES: [StatusOrbTone; 5] = [
    StatusOrbTone::Success,
    StatusOrbTone::Error,
    StatusOrbTone::Warning,
    StatusOrbTone::Info,
    StatusOrbTone::Loading,
];

fn orb_of(tone: &StatusOrbTone) -> impl IntoView {
    let tone = *tone;
    view! { <StatusOrb tone=tone /> }
}

fn small_orb_of(tone: &StatusOrbTone) -> impl IntoView {
    let tone = *tone;
    view! { <StatusOrb tone=tone size=StatusOrbSize::Sm /> }
}

/// Five tones at both sizes.
#[component]
pub fn StatusOrbDemo() -> impl IntoView {
    let orbs = TONES.iter().map(orb_of);
    let orbs = orbs.collect_view();
    let small_orbs = TONES.iter().map(small_orb_of);
    let small_orbs = small_orbs.collect_view();

    view! {
        <div class="flex flex-col items-center gap-6">
            <div class="flex items-center gap-4">{orbs}</div>
            <div class="flex items-center gap-3">{small_orbs}</div>
        </div>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <StatusOrbDemo /> }.into_any()
}
