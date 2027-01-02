use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_reactive_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

use super::model::Workflow;
use super::run::{Run, delay_of};

#[track_caller]
pub fn use_run_clock(
    window: &mut Window,
    cx: &mut App,
    run: &Run,
    workflow: &Workflow,
    is_on_screen: bool,
    on_beat: Callback<(u32, u32)>,
) {
    let is_visible = use_document_visible(window, cx);
    let delay = delay_of(run, workflow);
    let token = run.token;
    let beat = run.beat;
    let is_playing = is_on_screen && is_visible();
    use_reactive_cleanup_effect(
        window,
        cx,
        (delay, is_playing, token, beat),
        move |(delay, is_playing, token, beat)| {
            let Some(delay) = delay else {
                return;
            };
            if !is_playing {
                return;
            }
            let play = {
                let on_beat = on_beat.clone();
                move || on_beat.call((token, beat))
            };
            let timer = start_timeout(play, delay as u64);
            on_cleanup(move || timer.clear());
        },
    );
}
