use gpui::{point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::Pen;

use crate::components::lib::agent_run::SeriesSlot;

use super::parts::done_mark::{DoneLayer, DrawnStroke};
use super::parts::loops::{Beat, LoopLayer, MarkPose, beat, lap_at, value_at};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{LoopGate, use_loop_gate};

const DOT_COUNT: usize = 8;

const TURN_DEG: f64 = 360.0 / 8.0;

const WOBBLE_LAP_MS: f64 = 1200.0;

const DOT_STEP_MS: f64 = WOBBLE_LAP_MS / 8.0;

/// The size of a dot, in shares of the mark.
const DOT_SHARE: f64 = 0.16;

const RISE: Curve = Curve::Bezier(0.23, 1.0, 0.32, 1.0);

const SWAY: Curve = Curve::Bezier(0.45, 0.0, 0.55, 1.0);

/// How far a dot is from the centre, in dots.
const REACH: [Beat; 5] = [
    beat(0.0, 2.0, RISE),
    beat(0.2, 2.58, SWAY),
    beat(0.42, 1.86, SWAY),
    beat(0.62, 2.0, Curve::Linear),
    beat(1.0, 2.0, Curve::Linear),
];

const SCALE: [Beat; 5] = [
    beat(0.0, 1.0, RISE),
    beat(0.2, 1.12, SWAY),
    beat(0.42, 0.94, SWAY),
    beat(0.62, 1.0, Curve::Linear),
    beat(1.0, 1.0, Curve::Linear),
];

const OPACITY: [Beat; 5] = [
    beat(0.0, 0.35, RISE),
    beat(0.2, 1.0, SWAY),
    beat(0.42, 0.6, SWAY),
    beat(0.62, 0.35, Curve::Linear),
    beat(1.0, 0.35, Curve::Linear),
];

#[derive(Clone, Copy)]
struct DotPose {
    reach: f64,
    scale: f64,
    opacity: f64,
}

const fn dot(reach: f64, scale: f64, opacity: f64) -> DotPose {
    DotPose {
        reach,
        scale,
        opacity,
    }
}

const STILL_POSES: [DotPose; DOT_COUNT] = [
    dot(1.92, 0.96, 0.6),
    dot(2.5, 1.1, 1.0),
    dot(2.34, 1.06, 0.8),
    dot(2.1, 1.02, 0.5),
    dot(2.0, 1.0, 0.35),
    dot(2.0, 1.0, 0.35),
    dot(2.0, 1.0, 0.35),
    dot(1.96, 0.98, 0.45),
];

fn dot_at(index: usize, pose: MarkPose) -> DotPose {
    match pose {
        MarkPose::Still => STILL_POSES[index],
        MarkPose::At(elapsed_ms) => {
            let delay_ms = index as f64 * DOT_STEP_MS;
            let lap = lap_at(elapsed_ms, WOBBLE_LAP_MS, delay_ms);
            dot(
                value_at(&REACH, lap),
                value_at(&SCALE, lap),
                value_at(&OPACITY, lap),
            )
        }
    }
}

fn paint_dots(pen: &mut Pen<'_>, pose: MarkPose) {
    let mark = f64::from(pen.bounds.size.width);
    let middle = mark / 2.0;
    for index in 0..DOT_COUNT {
        let shown = dot_at(index, pose);
        let angle = (index as f64 * TURN_DEG).to_radians();
        let distance = shown.reach * DOT_SHARE * mark;
        let side = shown.scale * DOT_SHARE * mark;
        let radius = side / 2.0;
        let x = middle + angle.sin() * distance;
        let y = middle - angle.cos() * distance;
        let color = pen.ink.opacity(shown.opacity as f32);
        let corner = point(x - radius, y - radius);
        pen.rect(corner, size(side, side), radius, color);
    }
}

const RING_POINTS: usize = 72;

const RING_RADIUS: f32 = 7.7;

const MARK_CENTER: f32 = 12.0;

const DONE_WIDTH: f32 = 1.75;

/// A whole turn, from the top.
fn ring() -> Vec<(f32, f32)> {
    (0..=RING_POINTS)
        .map(|index| {
            let turn = index as f32 / RING_POINTS as f32;
            let angle = turn * std::f32::consts::TAU;
            let x = MARK_CENTER + angle.sin() * RING_RADIUS;
            let y = MARK_CENTER - angle.cos() * RING_RADIUS;
            (x, y)
        })
        .collect()
}

fn check() -> Vec<(f32, f32)> {
    vec![(8.9, 12.3), (11.0, 14.4), (15.1, 10.0)]
}

fn ring_mark(size: ThinkingSize, is_done: bool, gate: LoopGate) -> impl IntoElement {
    div()
        .look(mark_box_of(size))
        .child(LoopLayer::new(paint_dots, theme().primary, gate, is_done))
        .child(
            DoneLayer::new(is_done)
                .child(DrawnStroke::new(ring(), DONE_WIDTH).drawn_in(0.42, 0.0))
                .child(DrawnStroke::new(check(), DONE_WIDTH).drawn_in(0.26, 0.24)),
        )
}

struct ThinkingRing {
    key: Key,
    label: SharedString,
    size: ThinkingSize,
    is_done: bool,
}

component!(ThinkingRing);

impl ThinkingRing {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            label: DEFAULT_LABEL.into(),
            size: ThinkingSize::default(),
            is_done: false,
        }
    }

    fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    fn size(mut self, size: ThinkingSize) -> Self {
        self.size = size;
        self
    }

    fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }
}

impl RenderOnce for ThinkingRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gate = use_loop_gate(window, cx, !self.is_done);
        ThinkingStatus::new(self.label, self.size)
            .is_done(self.is_done)
            .can_loop(gate.can_loop)
            .child(ring_mark(self.size, self.is_done, gate))
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Planner",
    series: SeriesSlot::One,
};

const STEPS: &[&str] = &["Thinking", "Reading the brief", "Weighing three options"];

fn render_ring(state: IndicatorState) -> AnyElement {
    ThinkingRing::new()
        .label(state.label)
        .is_done(state.is_done)
        .size(ThinkingSize::Lg)
        .into_any_element()
}

pub struct Loading01 {
    key: Key,
}

component!(Loading01);
ndekoui_gpui::default_new!(Loading01);

impl Loading01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ThinkingDemo::new(AGENT, STEPS, render_ring).done_label("Plan ready")
    }
}
