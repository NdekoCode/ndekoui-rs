//! The time of the replay, as `app/_home/replay/use-replay-clock.ts` keeps
//! it. It runs while the stage is on screen and loops at the end.

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, use_cleanup_effect};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::script::TOTAL_MS;
use crate::components::answer::parts::in_view::use_in_view;

/// The id the stage takes, by which the page finds it.
pub const STAGE_ID: &str = "home-replay-stage";

const STAGE_SELECTOR: &str = "#home-replay-stage";

/// A tab put in the background stops the frames; on its return the replay
/// resumes, it does not jump.
const LONGEST_FRAME_MS: f64 = 100.0;

const IN_VIEW_SHARE: f64 = 0.35;

#[derive(Clone, Copy)]
pub struct ReplayClock {
    pub elapsed: Memo<f64>,
    pub is_playing: Memo<bool>,
    /// With reduced motion the replay never runs: each chapter shows its
    /// last frame.
    pub is_still: ReadSignal<bool>,
    playing_elapsed: Signal<f64>,
    still_elapsed: Signal<f64>,
    is_paused_by_viewer: Signal<bool>,
}

impl ReplayClock {
    pub fn toggle_playing(mut self) {
        self.is_paused_by_viewer.toggle();
    }

    pub fn seek(mut self, ms: f64) {
        if *self.is_still.peek() {
            self.still_elapsed.set(ms);
            return;
        }
        self.playing_elapsed.set(ms);
    }
}

async fn run(mut playing_elapsed: Signal<f64>) {
    let mut frames = Frames::start();
    let mut last_ms = 0.0;
    while let Some(now_ms) = frames.next().await {
        let frame_ms = now_ms - last_ms;
        last_ms = now_ms;
        let step = frame_ms.min(LONGEST_FRAME_MS);
        let reached = *playing_elapsed.peek() + step;
        playing_elapsed.set(reached % TOTAL_MS);
    }
}

pub fn use_replay_clock() -> ReplayClock {
    let is_still = use_prefers_reduced_motion();
    let is_in_view = use_in_view(STAGE_SELECTOR.to_string(), IN_VIEW_SHARE);
    let playing_elapsed = use_signal(|| 0.0_f64);
    let still_elapsed = use_signal(|| TOTAL_MS - 1.0);
    let is_paused_by_viewer = use_signal(|| false);
    let is_playing = use_memo(move || {
        let is_paused = is_paused_by_viewer();
        !is_paused && !is_still()
    });
    let is_running = use_memo(move || is_playing() && is_in_view());
    let elapsed = use_memo(move || {
        if is_still() {
            return still_elapsed();
        }
        playing_elapsed()
    });
    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let running = spawn(run(playing_elapsed));
        on_cleanup(move || running.cancel());
    });
    ReplayClock {
        elapsed,
        is_playing,
        is_still,
        playing_elapsed,
        still_elapsed,
        is_paused_by_viewer,
    }
}
