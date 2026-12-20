use std::time::Duration;

use leptos::prelude::*;

use crate::components::hooks::use_agent_run::use_document_visible;

use super::model::Workflow;
use super::run::{Run, delay_of};

/// Plays a run beat by beat, the way a backend would stream it: each beat is asked for once the one
/// before it has had its time. Nothing ticks off screen, in a hidden tab, or while the run waits.
pub fn use_run_clock(
    run: Signal<Run>,
    workflow: Signal<Workflow>,
    is_on_screen: Signal<bool>,
    on_beat: Callback<(u32, u32)>,
) {
    let is_visible = use_document_visible();
    let delay =
        Memo::new(move |_| run.with(|run| workflow.with(|workflow| delay_of(run, workflow))));
    let beat_key = Memo::new(move |_| run.with(|run| (run.token, run.beat)));
    let is_playing = Memo::new(move |_| is_on_screen.get() && is_visible.get());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let (token, beat) = beat_key.get();
        let playing = is_playing.get();
        let Some(delay) = delay.get() else {
            return;
        };
        if !playing {
            return;
        }
        let wait = Duration::from_secs_f64(delay.max(0.0) / 1000.0);
        let timer = set_timeout_with_handle(move || on_beat.run((token, beat)), wait).ok();
        on_cleanup(move || {
            if let Some(timer) = timer {
                timer.clear();
            }
        });
    });
}
