use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};

use gpui::Size;

use super::use_loops::LoopGate;

const MS_PER_SECOND: f64 = 1000.0;

/// A value at a share of the lap, and the curve that leads to the next one.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub at: f64,
    pub value: f64,
    pub curve: Curve,
}

pub const fn beat(at: f64, value: f64, curve: Curve) -> Beat {
    Beat { at, value, curve }
}

/// The share of the lap reached after `elapsed_ms`. A loop that has not begun waits at its start.
pub fn lap_at(elapsed_ms: f64, lap_ms: f64, delay_ms: f64) -> f64 {
    let running_ms = (elapsed_ms - delay_ms).max(0.0);
    (running_ms / lap_ms).fract()
}

pub fn value_at(beats: &[Beat], lap: f64) -> f64 {
    for pair in beats.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let is_inside = lap < to.at;
        if is_inside {
            let along = (lap - from.at) / (to.at - from.at);
            let share = from.curve.ease(along as f32);
            return from.value + (to.value - from.value) * f64::from(share);
        }
    }
    beats.last().map_or(0.0, |last| last.value)
}

/// What a mark shows: a moment of its loop, or the pose that stands for it without motion.
#[derive(Clone, Copy, Debug)]
pub enum MarkPose {
    Still,
    At(f64),
}

pub type PaintMark = fn(&mut Pen<'_>, MarkPose);

struct LoopedMark {
    paint: PaintMark,
    is_looping: bool,
    shows_still: bool,
    elapsed_ms: f64,
}

impl LoopedMark {
    fn new(paint: PaintMark) -> Self {
        Self {
            paint,
            is_looping: false,
            shows_still: false,
            elapsed_ms: 0.0,
        }
    }

    fn follow(&mut self, gate: LoopGate, is_done: bool) {
        let starts = gate.can_loop && !self.is_looping;
        if starts {
            self.elapsed_ms = 0.0;
        }
        self.is_looping = gate.can_loop;
        self.shows_still = gate.is_still && !is_done;
    }
}

impl Scene for LoopedMark {
    fn fit(&mut self, _room: Size<f64>, _is_still: bool) {}

    fn step(&mut self, seconds: f64, _now: f64) -> Pace {
        if !self.is_looping {
            return Pace::Rest;
        }
        self.elapsed_ms += seconds * MS_PER_SECOND;
        Pace::Smooth
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let mut pose = MarkPose::At(self.elapsed_ms);
        if self.shows_still {
            pose = MarkPose::Still;
        }
        (self.paint)(pen, pose);
    }
}

/// The moving part of a mark. It fades out once the work is done.
pub struct LoopLayer {
    key: Key,
    paint: PaintMark,
    color: Hsla,
    gate: LoopGate,
    is_done: bool,
}

component!(LoopLayer);

impl LoopLayer {
    #[track_caller]
    pub fn new(paint: PaintMark, color: Hsla, gate: LoopGate, is_done: bool) -> Self {
        Self {
            key: Key::here(),
            paint,
            color,
            gate,
            is_done,
        }
    }
}

fn fade_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .opacity(0.0)
            .transition(Moves::OPACITY, 150, Curve::OutStrong);
    }
    Look::new()
        .opacity(1.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
}

impl RenderOnce for LoopLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let paint = self.paint;
        let mark = use_hook(window, cx, || CopyValue::new(LoopedMark::new(paint)));
        mark.with_mut(|mark| mark.follow(self.gate, self.is_done));
        let color = Look::new().text_color(self.color);
        Stage::new(mark).look(cn([color, fade_of(self.is_done)]))
    }
}
