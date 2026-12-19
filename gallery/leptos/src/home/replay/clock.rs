//! The time of the replay, as `app/_home/replay/use-replay-clock.ts` keeps
//! it. It runs while the stage is on screen and loops at the end.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use super::script::TOTAL_MS;
use crate::home::frames::use_frames;

/// A tab put in the background stops the frames; on its return the replay
/// resumes, it does not jump.
const LONGEST_FRAME_MS: f64 = 100.0;

const IN_VIEW_SHARE: f64 = 0.35;

#[derive(Clone, Copy)]
pub struct ReplayClock {
    pub elapsed: Signal<f64>,
    pub is_playing: Signal<bool>,
    /// With reduced motion the replay never runs: each chapter shows its
    /// last frame.
    pub is_still: Signal<bool>,
    playing_elapsed: RwSignal<f64>,
    still_elapsed: RwSignal<f64>,
    is_paused_by_viewer: RwSignal<bool>,
}

impl ReplayClock {
    pub fn toggle_playing(self) {
        self.is_paused_by_viewer
            .update(|is_paused| *is_paused = !*is_paused);
    }

    pub fn seek(self, ms: f64) {
        if self.is_still.get_untracked() {
            self.still_elapsed.set(ms);
            return;
        }
        self.playing_elapsed.set(ms);
    }
}

pub fn use_replay_clock(stage: NodeRef<Div>) -> ReplayClock {
    let is_still = use_prefers_reduced_motion();
    let is_in_view = use_in_view(stage, IN_VIEW_SHARE);
    let playing_elapsed = RwSignal::new(0.0_f64);
    let still_elapsed = RwSignal::new(TOTAL_MS - 1.0);
    let is_paused_by_viewer = RwSignal::new(false);
    let is_playing = Signal::derive(move || {
        let is_paused = is_paused_by_viewer.get();
        !is_paused && !is_still.get()
    });
    let is_running = Memo::new(move |_| is_playing.get() && is_in_view.get());
    let elapsed = Signal::derive(move || {
        if is_still.get() {
            return still_elapsed.get();
        }
        playing_elapsed.get()
    });
    let advance = Callback::new(move |frame_ms: f64| {
        let step = frame_ms.min(LONGEST_FRAME_MS);
        let reached = playing_elapsed.get_untracked() + step;
        playing_elapsed.set(reached % TOTAL_MS);
    });
    use_frames(Signal::from(is_running), advance);
    ReplayClock {
        elapsed,
        is_playing,
        is_still,
        playing_elapsed,
        still_elapsed,
        is_paused_by_viewer,
    }
}
