use gpui::{point, size};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::Pen;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::speech_envelope::noise_at;

use super::parts::done_mark::{DoneLayer, DrawnStroke};
use super::parts::loops::{Beat, LoopLayer, MarkPose, beat, lap_at, value_at};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{LoopGate, use_loop_gate};

const BAR_COUNT: usize = 5;

/// Where each bar is, and its size at rest, in shares of the mark.
const BAR_LEFTS: [f64; BAR_COUNT] = [0.26875, 0.36875, 0.46875, 0.56875, 0.66875];

const BAR_TOP: f64 = 0.47917;

const BAR_SIDE: f64 = 0.0625;

const BAR_REACH: [f64; BAR_COUNT] = [2.1, 2.7, 2.8, 2.6, 2.0];

const BAR_CYCLES_MS: [f64; BAR_COUNT] = [880.0, 1060.0, 940.0, 1140.0, 1000.0];

const BAR_DELAYS_MS: [f64; BAR_COUNT] = [0.0, 140.0, 60.0, 200.0, 100.0];

const STILL_SCALES: [f64; BAR_COUNT] = [1.5, 2.3, 1.8, 2.5, 1.3];

/// When each sound rises, then falls.
const SOUNDS: [(f64, f64); 3] = [(0.08, 0.3), (0.4, 0.62), (0.72, 0.92)];

const FALLEN_SHARE: f64 = 0.25;

const METER_SEED: f64 = 7.0;

const KICK: Curve = Curve::Bezier(0.23, 1.0, 0.32, 1.0);

const FALL: Curve = Curve::Bezier(0.45, 0.0, 0.55, 1.0);

fn meter_of(index: usize) -> Vec<Beat> {
    let reach = BAR_REACH[index];
    let mut beats = vec![beat(0.0, 1.0, KICK)];
    for (sound_index, (kicks_at, falls_at)) in SOUNDS.into_iter().enumerate() {
        let place = index * SOUNDS.len() + sound_index;
        let strength = 0.45 + 0.55 * noise_at(place as f64, METER_SEED);
        let kicked = 1.0 + (reach - 1.0) * strength;
        let fallen = 1.0 + (kicked - 1.0) * FALLEN_SHARE;
        beats.push(beat(kicks_at, kicked, FALL));
        beats.push(beat(falls_at, fallen, KICK));
    }
    beats.push(beat(1.0, 1.0, Curve::Linear));
    beats
}

fn scale_at(index: usize, pose: MarkPose) -> f64 {
    match pose {
        MarkPose::Still => STILL_SCALES[index],
        MarkPose::At(elapsed_ms) => {
            let lap = lap_at(elapsed_ms, BAR_CYCLES_MS[index], BAR_DELAYS_MS[index]);
            value_at(&meter_of(index), lap)
        }
    }
}

fn paint_meter(pen: &mut Pen<'_>, pose: MarkPose) {
    let mark = f64::from(pen.bounds.size.width);
    let width = mark * BAR_SIDE;
    let middle = mark * (BAR_TOP + BAR_SIDE / 2.0);
    for (index, left) in BAR_LEFTS.into_iter().enumerate() {
        let height = width * scale_at(index, pose);
        let corner = point(mark * left, middle - height / 2.0);
        pen.rect(corner, size(width, height), width / 2.0, pen.ink);
    }
}

fn helmet() -> impl IntoElement {
    let ink = theme().foreground;
    let outline = Look::new().stroke(ink).stroke_width(px(1.75));
    let visor = Look::new()
        .stroke(ink)
        .stroke_width(px(1.5))
        .fill(ink.opacity(0.06));
    paint::vector(24.0, 24.0)
        .look(Look::new().absolute().inset_0().size_full())
        .shape(
            paint::path("M3.5 19.5V12a8.5 8.5 0 0 1 17 0v7.5")
                .look(outline.clone())
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("M2.75 19.5h18.5")
                .look(outline)
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round"),
        )
        .shape(paint::rect(5.5, 8.75, 13.0, 7.0, 3.5).look(visor))
}

const CHECK_WIDTH: f32 = 1.5;

fn check() -> Vec<(f32, f32)> {
    vec![(9.6, 12.5), (11.3, 14.2), (14.6, 10.6)]
}

fn visor_mark(size: ThinkingSize, is_done: bool, gate: LoopGate) -> impl IntoElement {
    div()
        .look(mark_box_of(size))
        .child(helmet())
        .child(LoopLayer::new(paint_meter, theme().primary, gate, is_done))
        .child(
            DoneLayer::new(is_done)
                .child(DrawnStroke::new(check(), CHECK_WIDTH).drawn_in(0.28, 0.12)),
        )
}

struct ThinkingVisor {
    key: Key,
    label: SharedString,
    size: ThinkingSize,
    is_done: bool,
}

component!(ThinkingVisor);

impl ThinkingVisor {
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

impl RenderOnce for ThinkingVisor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gate = use_loop_gate(window, cx, !self.is_done);
        ThinkingStatus::new(self.label, self.size)
            .is_done(self.is_done)
            .can_loop(gate.can_loop)
            .child(visor_mark(self.size, self.is_done, gate))
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Reviewer",
    series: SeriesSlot::Four,
};

const STEPS: &[&str] = &[
    "Thinking",
    "Listening to the Goma call",
    "Noting the action items",
];

fn render_visor(state: IndicatorState) -> AnyElement {
    ThinkingVisor::new()
        .label(state.label)
        .is_done(state.is_done)
        .size(ThinkingSize::Lg)
        .into_any_element()
}

pub struct Loading04 {
    key: Key,
}

component!(Loading04);
ndekoui_gpui::default_new!(Loading04);

impl Loading04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ThinkingDemo::new(AGENT, STEPS, render_visor).done_label("Notes ready")
    }
}
