use gpui::{point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::Pen;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::parts::loops::{LoopLayer, MarkPose, beat, lap_at, value_at};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{LoopGate, use_loop_gate};

const BAR_COUNT: usize = 5;

const PEAKS: [f64; BAR_COUNT] = [2.3, 2.9, 3.1, 2.8, 2.2];

const STILL_SCALES: [f64; BAR_COUNT] = [1.5, 2.6, 3.1, 2.1, 1.3];

const SWELL_MS: f64 = 1150.0;

const BAR_STEP_MS: f64 = 120.0;

const RISE: Curve = Curve::Bezier(0.33, 0.0, 0.2, 1.0);

const FALL: Curve = Curve::Bezier(0.45, 0.0, 0.55, 1.0);

/// The size of a bar at rest, in shares of the mark.
const BAR_WIDTH: f64 = 0.13;

const BAR_HEIGHT: f64 = 0.32;

fn scale_at(index: usize, pose: MarkPose) -> f64 {
    match pose {
        MarkPose::Still => STILL_SCALES[index],
        MarkPose::At(elapsed_ms) => {
            let swell = [
                beat(0.0, 1.0, RISE),
                beat(0.3, PEAKS[index], FALL),
                beat(0.68, 1.0, Curve::Linear),
                beat(1.0, 1.0, Curve::Linear),
            ];
            let delay_ms = index as f64 * BAR_STEP_MS;
            value_at(&swell, lap_at(elapsed_ms, SWELL_MS, delay_ms))
        }
    }
}

fn paint_bars(pen: &mut Pen<'_>, pose: MarkPose) {
    let mark = f64::from(pen.bounds.size.width);
    let width = mark * BAR_WIDTH;
    let step = (mark - width) / (BAR_COUNT - 1) as f64;
    for index in 0..BAR_COUNT {
        let height = mark * BAR_HEIGHT * scale_at(index, pose);
        let left = index as f64 * step;
        let top = (mark - height) / 2.0;
        pen.rect(point(left, top), size(width, height), width / 2.0, pen.ink);
    }
}

fn wave_mark(size: ThinkingSize, is_done: bool, gate: LoopGate) -> impl IntoElement {
    let centered = Look::new().flex().items_center().justify_center();
    div()
        .look(cn([mark_box_of(size), centered]))
        .child(LoopLayer::new(paint_bars, theme().primary, gate, is_done))
        .when(is_done, |mark| {
            mark.child(
                DrawnCheck::new()
                    .tone(DrawnCheckTone::Success)
                    .look(Look::new().size_full()),
            )
        })
}

struct ThinkingWave {
    key: Key,
    label: SharedString,
    size: ThinkingSize,
    is_done: bool,
    is_compact: bool,
}

component!(ThinkingWave);

impl ThinkingWave {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            label: DEFAULT_LABEL.into(),
            size: ThinkingSize::default(),
            is_done: false,
            is_compact: false,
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

    /// Without its words, to stand beside a name.
    fn is_compact(mut self, is_compact: bool) -> Self {
        self.is_compact = is_compact;
        self
    }
}

impl RenderOnce for ThinkingWave {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gate = use_loop_gate(window, cx, !self.is_done);
        ThinkingStatus::new(self.label, self.size)
            .is_done(self.is_done)
            .can_loop(gate.can_loop)
            .shows_label(!self.is_compact)
            .child(wave_mark(self.size, self.is_done, gate))
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Writer",
    series: SeriesSlot::Two,
};

const STEPS: &[&str] = &["Thinking", "Reading the thread", "Drafting a reply"];

fn render_wave(state: IndicatorState) -> AnyElement {
    ThinkingWave::new()
        .label(state.label)
        .is_done(state.is_done)
        .size(ThinkingSize::Lg)
        .into_any_element()
}

fn render_compact_wave(state: IndicatorState) -> AnyElement {
    ThinkingWave::new()
        .label(state.label)
        .is_done(state.is_done)
        .size(ThinkingSize::Sm)
        .is_compact(true)
        .into_any_element()
}

pub struct Loading02 {
    key: Key,
}

component!(Loading02);
ndekoui_gpui::default_new!(Loading02);

impl Loading02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ThinkingDemo::new(AGENT, STEPS, render_wave)
            .done_label("Reply ready")
            .render_beside_name(render_compact_wave)
    }
}
