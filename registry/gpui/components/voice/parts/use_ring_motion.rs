use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

use super::level::follow_level;
use super::ring_pace::{BASE_PACE, POLL_MS, POLL_S, START_LEVEL, heard_level_of, pace_of, rate_of};
use super::use_play_while_seen::PlayWhileSeen;

const LANDING: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const AT_ONCE: Transition = Transition::tween(0.0, EASE_OUT_STRONG);

/// Where the bars are in their laps, and how much of the lap shows. The strength goes to 0 when the ring rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingMotion {
    pub lap: f64,
    pub strength: f64,
}

#[derive(Clone, Copy)]
struct Laps {
    is_running: bool,
    lap: f64,
    pace: i32,
    level: f64,
    elapsed: f64,
    polled: f64,
    last_time: f64,
}

impl Laps {
    fn start(time: f64) -> Self {
        Self {
            is_running: true,
            lap: 0.0,
            pace: BASE_PACE,
            level: START_LEVEL,
            elapsed: 0.0,
            polled: 0.0,
            last_time: time,
        }
    }

    fn listen(&mut self) {
        let poll = POLL_MS as f64;
        while self.elapsed - self.polled >= poll {
            self.polled += poll;
            let heard = heard_level_of(self.polled);
            self.level = follow_level(self.level, heard, POLL_S);
            self.pace = pace_of(self.level);
        }
    }

    fn advance(&mut self, time: f64) {
        let step = time - self.last_time;
        self.last_time = time;
        self.elapsed += step;
        self.lap += step * rate_of(self.pace);
        self.listen();
    }
}

fn landing_of(is_looping: bool, is_still: bool) -> Transition {
    let is_instant = is_looping || is_still;
    if is_instant {
        return AT_ONCE;
    }
    LANDING
}

fn strength_of(is_looping: bool) -> f64 {
    if is_looping {
        return 1.0;
    }
    0.0
}

/// The laps go on from where they were when the ring comes back on screen, and start again after a rest.
#[track_caller]
pub fn use_ring_motion(
    window: &mut Window,
    cx: &mut App,
    seen: PlayWhileSeen,
    is_active: bool,
) -> RingMotion {
    let is_looping = is_active && !seen.is_still;
    let is_live = is_looping && seen.is_playing;
    let time = use_running_time(window, cx, is_live);
    let kept = use_hook(window, cx, || CopyValue::new(Laps::start(0.0)));
    let mut laps = kept.get();
    let has_started = is_looping && !laps.is_running;
    if has_started {
        laps = Laps::start(time);
    }
    laps.is_running = is_looping;
    if is_live {
        laps.advance(time);
    }
    kept.set(laps);
    let landing = landing_of(is_looping, seen.is_still);
    let strength = use_moving_value(window, cx, strength_of(is_looping), &landing, 0.0);
    RingMotion {
        lap: laps.lap,
        strength,
    }
}
