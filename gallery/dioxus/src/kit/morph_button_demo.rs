//! The morph button's demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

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
pub fn MorphButtonDemo() -> Element {
    let mut state = use_signal(|| MorphState::Idle);
    let timeouts = use_timeouts();
    let publish = move |_| {
        state.set(MorphState::Busy);
        timeouts.schedule(move || state.set(MorphState::Done), BUSY_MS);
        let reset_delay = BUSY_MS + DONE_MS;
        timeouts.schedule(move || state.set(MorphState::Idle), reset_delay);
    };

    rsx! {
        MorphButton { state: state(), labels: save_labels(), onclick: publish }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        MorphButtonDemo {}
    }
}
