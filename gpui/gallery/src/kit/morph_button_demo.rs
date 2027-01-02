use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

const BUSY_MS: u64 = 900;

const DONE_MS: u64 = 1400;

fn save_labels() -> MorphLabels {
    MorphLabels::new("Publish version", "Publishing", "Published")
}

pub struct MorphButtonDemo {
    key: Key,
}

component!(MorphButtonDemo);
ndekoui_gpui::default_new!(MorphButtonDemo);

#[allow(dead_code)]
impl MorphButtonDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MorphButtonDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || MorphState::Idle);
        let timeouts = use_timeouts(window, cx);
        let publish = move |_| {
            state.set(MorphState::Busy);
            timeouts.schedule(move || state.set(MorphState::Done), BUSY_MS);
            let reset_delay = BUSY_MS + DONE_MS;
            timeouts.schedule(move || state.set(MorphState::Idle), reset_delay);
        };

        MorphButton::new()
            .state(state())
            .labels(save_labels())
            .on_click(publish)
    }
}
