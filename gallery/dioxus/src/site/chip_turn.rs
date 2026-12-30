use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::title_chip::{HOLD_MS, next_index_of};
use crate::components::answer::parts::in_view::use_in_view;

const IN_VIEW_SHARE: f64 = 0.0;

#[derive(Clone, Copy)]
pub struct ChipTurn {
    pub index: Signal<usize>,
    pub is_still: ReadSignal<bool>,
}

pub fn use_chip_turn(chip_selector: &str, total: usize) -> ChipTurn {
    let is_in_view = use_in_view(chip_selector.to_string(), IN_VIEW_SHARE);
    let is_still = use_prefers_reduced_motion();
    let mut index = use_signal(|| 0_usize);
    let is_running = use_memo(move || is_in_view() && !is_still());
    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let show_next = move || {
            let next = next_index_of(*index.peek(), total);
            index.set(next);
        };
        let timer = start_interval(show_next, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    ChipTurn { index, is_still }
}
