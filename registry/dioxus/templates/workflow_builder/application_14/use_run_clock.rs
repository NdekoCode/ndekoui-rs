use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::visibility::use_document_visible;

use super::model::Workflow;
use super::run::{Run, delay_of};

/// Plays a run beat by beat, the way a backend would stream it: each beat is asked for once the one
/// before it has had its time. Nothing ticks off screen, in a hidden tab, or while the run waits.
/// `on_beat` gets the token of the run and the beat to play.
pub fn use_run_clock(
    run: &Run,
    workflow: &Workflow,
    is_on_screen: bool,
    on_beat: Callback<(u32, u32)>,
) {
    let is_visible = use_document_visible();
    let delay = delay_of(run, workflow);
    let token = run.token;
    let beat = run.beat;
    let is_playing = is_on_screen && is_visible();
    use_cleanup_effect(use_reactive!(|delay, is_playing, token, beat| {
        let Some(delay) = delay else {
            return;
        };
        if !is_playing {
            return;
        }
        let play = move || on_beat.call((token, beat));
        let timer = start_timeout(play, delay as u64);
        on_cleanup(move || timer.clear());
    }));
}
