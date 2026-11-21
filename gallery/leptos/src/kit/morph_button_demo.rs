//! The morph button's demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

const BUSY_MS: u64 = 900;

const DONE_MS: u64 = 1400;

fn save_labels() -> MorphLabels {
    MorphLabels::new("Publish version", "Publishing", "Published")
}

/// A publish button that works for a moment, says it is done, then waits
/// again.
#[component]
pub fn MorphButtonDemo() -> impl IntoView {
    let state = RwSignal::new(MorphState::Idle);
    let timeouts = use_timeouts();
    let publish = move |_| {
        state.set(MorphState::Busy);
        timeouts.schedule(move || state.set(MorphState::Done), BUSY_MS);
        let reset_delay = BUSY_MS + DONE_MS;
        timeouts.schedule(move || state.set(MorphState::Idle), reset_delay);
    };

    view! { <MorphButton state=state labels=save_labels() on_click=publish /> }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <MorphButtonDemo /> }.into_any()
}
