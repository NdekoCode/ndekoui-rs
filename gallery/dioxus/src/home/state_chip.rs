use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::answer::parts::in_view::use_in_view;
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

const CHIP_ID: &str = "home-state-chip";

const CHIP_SELECTOR: &str = "#home-state-chip";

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
pub fn StateChip(word: &'static str) -> Element {
    let is_in_view = use_in_view(CHIP_SELECTOR.to_string(), IN_VIEW_SHARE);
    let is_still = use_prefers_reduced_motion();
    let mut index = use_signal(|| 0_usize);
    let is_running = use_memo(move || is_in_view() && !is_still());
    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let show_next = move || {
            let next = next_index_of(*index.peek());
            index.set(next);
        };
        let timer = start_interval(show_next, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let tone = tone_at(index(), is_still());
    rsx! {
        span {
            id: CHIP_ID,
            class: "bg-foreground/[0.06] inline-flex items-center gap-[0.16em] rounded-full py-[0.05em] ps-[0.08em] pe-[0.3em] align-bottom",
            StatusOrb { tone, class: "size-[0.84em] p-[0.06em] [&_svg]:size-[0.42em]" }
            {word}
        }
    }
}
