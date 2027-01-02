use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::speech_envelope::speech_level_at;

const OPENING_MS: u64 = 700;

const VOICE_SEED: f64 = 1.7;

#[allow(dead_code, reason = "an app that opens a real microphone sets Blocked")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MicState {
    #[default]
    Off,
    Asking,
    On,
    Blocked,
}

/// A simulated microphone: it opens after a moment, then hears a voice computed here.
/// An app with a real one keeps the same methods and sets `state` from it.
#[derive(Clone, Copy, PartialEq)]
pub struct Recorder {
    pub state: Signal<MicState>,
    pub is_ready: Signal<bool>,
    opening: Timeouts,
}

impl Recorder {
    pub fn start(self) {
        let state = self.state;
        self.discard();
        state.set(MicState::Asking);
        self.opening
            .schedule(move || state.set(MicState::On), OPENING_MS);
    }

    pub fn finish(self) {
        self.state.set(MicState::Off);
        self.is_ready.set(true);
    }

    pub fn level(self) -> f64 {
        speech_level_at(now_ms(), VOICE_SEED)
    }

    pub fn discard(self) {
        self.opening.clear_all();
        self.state.set(MicState::Off);
        self.is_ready.set(false);
    }
}

#[track_caller]
pub fn use_recorder(window: &mut Window, cx: &mut App) -> Recorder {
    Recorder {
        state: use_signal(window, cx, MicState::default),
        is_ready: use_signal(window, cx, || false),
        opening: use_timeouts(window, cx),
    }
}
