use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const TONES: [StatusOrbTone; 4] = [
    StatusOrbTone::Loading,
    StatusOrbTone::Warning,
    StatusOrbTone::Success,
    StatusOrbTone::Error,
];

const SETTLED_TONE: StatusOrbTone = StatusOrbTone::Success;

const HOLD_MS: u64 = 2200;

const IN_VIEW_SHARE: f64 = 0.0;

fn next_index_of(index: usize) -> usize {
    let next = index + 1;
    next % TONES.len()
}

fn tone_at(index: usize, is_still: bool) -> StatusOrbTone {
    if is_still {
        return SETTLED_TONE;
    }
    TONES[index]
}

#[component]
pub fn StateChip(word: &'static str) -> impl IntoView {
    let chip = NodeRef::<Span>::new();
    let is_in_view = use_in_view(chip, IN_VIEW_SHARE);
    let is_still = use_prefers_reduced_motion();
    let index = RwSignal::new(0_usize);
    let is_running = Memo::new(move |_| is_in_view.get() && !is_still.get());
    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let show_next = move || index.update(|index| *index = next_index_of(*index));
        let timer = start_interval(show_next, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let tone = Signal::derive(move || tone_at(index.get(), is_still.get()));
    view! {
        <span
            node_ref=chip
            class="bg-foreground/[0.06] inline-flex items-center gap-[0.16em] rounded-full py-[0.05em] ps-[0.08em] pe-[0.3em] align-bottom"
        >
            <StatusOrb tone class="size-[0.84em] p-[0.06em] [&_svg]:size-[0.42em]" />
            {word}
        </span>
    }
}
