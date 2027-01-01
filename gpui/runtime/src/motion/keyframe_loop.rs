use gpui::{App, Bounds, Pixels, Point, Styled, Window};
pub use ndekoui_core::motion::{EASE_IN_OUT, LoopTiming, LoopValue};

use super::carry::Mover;
use super::course::mixed;
use super::pose::pixels;
use crate::look::Look;
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

const MS_PER_SECOND: f64 = 1000.0;
const HALF: f64 = 0.5;
const AT_REST: f64 = 1.0;

/// Values an element goes through again and again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyframeLoop {
    values: Vec<LoopValue>,
    timing: Option<LoopTiming>,
}

impl KeyframeLoop {
    pub fn still() -> Self {
        Self::default()
    }

    pub fn new(values: &[LoopValue], timing: LoopTiming) -> Self {
        Self {
            values: values.to_vec(),
            timing: Some(timing),
        }
    }
}

#[derive(Default)]
struct Playing {
    plan: KeyframeLoop,
    started_at: f64,
    natural_height: Option<f64>,
}

impl Playing {
    /// The part of the present turn, 0 before the loop starts.
    fn turn_at(&self, timing: &LoopTiming, now: f64) -> f64 {
        let duration_ms = timing.duration * MS_PER_SECOND;
        let delay_ms = timing.delay * MS_PER_SECOND;
        let elapsed_ms = now - self.started_at - delay_ms;
        let has_no_length = duration_ms <= 0.0;
        let is_waiting = elapsed_ms < 0.0;
        if has_no_length || is_waiting {
            return 0.0;
        }
        let turns = elapsed_ms / duration_ms;
        turns.fract()
    }

    fn look_at(&self, now: f64) -> Look {
        let mut look = Look::new();
        let Some(timing) = &self.plan.timing else {
            return look;
        };
        let turn = self.turn_at(timing, now);
        for value in &self.plan.values {
            match value {
                LoopValue::Opacity(frames) => {
                    let eased = timing.ease.ease(turn);
                    let opacity = value_between(frames, eased, |share| share);
                    look = look.opacity(opacity as f32);
                }
                LoopValue::Scale(frames) => {
                    let scale = value_between(frames, turn, |share| timing.ease.ease(share));
                    look = look.scale(scale as f32);
                }
                LoopValue::ScaleY(frames) => {
                    let scale = value_between(frames, turn, |share| timing.ease.ease(share));
                    look = self.squeezed(look, scale);
                }
            }
        }
        look
    }

    /// A height scaled from the middle, once the real height is known.
    fn squeezed(&self, look: Look, scale: f64) -> Look {
        let Some(natural) = self.natural_height else {
            return look;
        };
        let height = natural * scale;
        let margin = (natural - height) * HALF;
        look.h(pixels(height)).my(pixels(margin))
    }
}

fn value_between(frames: &[f64], turn: f64, ease: impl Fn(f64) -> f64) -> f64 {
    let Some(last) = frames.len().checked_sub(1) else {
        return AT_REST;
    };
    let place = turn * last as f64;
    let index = place.floor() as usize;
    let from = frames[index.min(last)];
    let to = frames[(index + 1).min(last)];
    let share = ease(place.fract());
    mixed(from, to, share)
}

/// `look()` goes on the element. One that moves its `ScaleY` also ends with `.carried(mark)`.
#[derive(Clone, Copy, PartialEq)]
pub struct KeyframeLoopMark {
    playing: CopyValue<Playing>,
}

impl KeyframeLoopMark {
    pub fn look(&self) -> Look {
        self.playing.with(|playing| playing.look_at(now_ms()))
    }
}

impl Mover for KeyframeLoopMark {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        self.playing.with_mut(|playing| {
            playing
                .natural_height
                .get_or_insert(f64::from(bounds.size.height));
        });
        Point::default()
    }
}

#[track_caller]
pub fn use_keyframe_loop(
    window: &mut Window,
    cx: &mut App,
    plan: &KeyframeLoop,
) -> KeyframeLoopMark {
    let playing = use_hook(window, cx, || CopyValue::new(Playing::default()));
    playing.with_mut(|playing| {
        let is_same = playing.plan == *plan;
        if !is_same {
            playing.plan = plan.clone();
            playing.started_at = now_ms();
        }
    });
    let is_moving = plan.timing.is_some();
    if is_moving {
        window.request_animation_frame();
    }
    KeyframeLoopMark { playing }
}
