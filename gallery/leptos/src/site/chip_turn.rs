use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use super::title_chip::{HOLD_MS, next_index_of};

const IN_VIEW_SHARE: f64 = 0.0;

#[derive(Clone, Copy)]
pub struct ChipTurn {
    pub index: ReadSignal<usize>,
    pub is_still: Signal<bool>,
}

pub fn use_chip_turn(chip: NodeRef<Span>, total: usize) -> ChipTurn {
    let is_in_view = use_in_view(chip, IN_VIEW_SHARE);
    let is_still = use_prefers_reduced_motion();
    let (index, set_index) = signal(0_usize);
    let is_running = Memo::new(move |_| is_in_view.get() && !is_still.get());
    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let show_next = move || set_index.update(|index| *index = next_index_of(*index, total));
        let timer = start_interval(show_next, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    ChipTurn { index, is_still }
}
