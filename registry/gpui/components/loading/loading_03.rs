use gpui::PathBuilder;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::Pen;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::parts::loops::{Beat, LoopLayer, MarkPose, beat, lap_at, value_at};
use super::parts::thinking_demo::{IndicatorState, ThinkingDemo, ThinkingDemoAgent};
use super::parts::thinking_status::{DEFAULT_LABEL, ThinkingSize, ThinkingStatus, mark_box_of};
use super::parts::use_loops::{LoopGate, use_loop_gate};

/// Four corners from the centre of the mark, which is 24 wide.
type Shape = [(f64, f64); 4];

const DIAMOND: Shape = [(0.0, -7.0), (7.0, 0.0), (0.0, 7.0), (-7.0, 0.0)];

const POINT: Shape = [(0.0, 0.0), (-3.5, -3.5), (0.0, -7.0), (3.5, -3.5)];

const VIEW_SIDE: f64 = 24.0;

const TURN_CYCLE_MS: f64 = 1500.0;

const TURNED_AT: f64 = 0.42;

const TURN_DEG: f64 = 90.0;

const RISE: Curve = Curve::Bezier(0.23, 1.0, 0.32, 1.0);

const FALL: Curve = Curve::Bezier(0.45, 0.0, 0.55, 1.0);

const SPRING_DAMPING: f64 = 0.75;

const SPRING_DECAY_RATIO: f64 = 500.0;

const GLINT_ANGLE: f64 = 270.0;

const ECHO_ANGLE: f64 = 90.0;

/// How long the point on top grows.
const GLINT: [Beat; 5] = [
    beat(0.0, 1.0, Curve::Linear),
    beat(0.2, 1.0, RISE),
    beat(0.44, 1.62, FALL),
    beat(0.8, 1.0, Curve::Linear),
    beat(1.0, 1.0, Curve::Linear),
];

const ECHO: [Beat; 5] = [
    beat(0.0, 1.0, Curve::Linear),
    beat(0.24, 1.0, RISE),
    beat(0.46, 1.22, FALL),
    beat(0.76, 1.0, Curve::Linear),
    beat(1.0, 1.0, Curve::Linear),
];

struct SparkPose {
    turn: f64,
    glint: f64,
    echo: f64,
}

/// A spring that passes its goal once, then settles.
fn spring_at(progress: f64) -> f64 {
    let decay = SPRING_DECAY_RATIO.ln();
    let undamped = (1.0 - SPRING_DAMPING * SPRING_DAMPING).sqrt();
    let frequency = decay / SPRING_DAMPING * undamped;
    let ratio = SPRING_DAMPING / undamped;
    let angle = frequency * progress;
    let envelope = (-decay * progress).exp();
    let swing = angle.cos() + ratio * angle.sin();
    1.0 - envelope * swing
}

fn turn_at(lap: f64) -> f64 {
    let has_turned = lap >= TURNED_AT;
    if has_turned {
        return TURN_DEG;
    }
    spring_at(lap / TURNED_AT) * TURN_DEG
}

fn spark_at(pose: MarkPose) -> SparkPose {
    match pose {
        MarkPose::Still => SparkPose {
            turn: TURN_DEG,
            glint: 1.5,
            echo: 1.16,
        },
        MarkPose::At(elapsed_ms) => {
            let lap = lap_at(elapsed_ms, TURN_CYCLE_MS, 0.0);
            SparkPose {
                turn: turn_at(lap),
                glint: value_at(&GLINT, lap),
                echo: value_at(&ECHO, lap),
            }
        }
    }
}

/// Stretches the shape upwards, then turns it around the centre of the mark.
fn paint_shape(pen: &mut Pen<'_>, shape: Shape, length: f64, angle: f64) {
    let unit = f64::from(pen.bounds.size.width) / VIEW_SIDE;
    let middle = VIEW_SIDE / 2.0;
    let (sine, cosine) = angle.to_radians().sin_cos();
    let corners = shape.map(|(x, y)| {
        let y = y * length;
        let turned_x = x * cosine - y * sine;
        let turned_y = x * sine + y * cosine;
        pen.at((middle + turned_x) * unit, (middle + turned_y) * unit)
    });
    let mut path = PathBuilder::fill();
    path.add_polygon(&corners, true);
    pen.path(path, pen.ink);
}

fn paint_spark(pen: &mut Pen<'_>, pose: MarkPose) {
    let spark = spark_at(pose);
    paint_shape(pen, DIAMOND, 1.0, spark.turn);
    paint_shape(pen, POINT, spark.glint, spark.turn + GLINT_ANGLE);
    paint_shape(pen, POINT, spark.echo, spark.turn + ECHO_ANGLE);
}

fn spark_mark(size: ThinkingSize, is_done: bool, gate: LoopGate) -> impl IntoElement {
    let centered = Look::new().flex().items_center().justify_center();
    let color = theme().foreground;
    div()
        .look(cn([mark_box_of(size), centered]))
        .child(LoopLayer::new(paint_spark, color, gate, is_done))
        .when(is_done, |mark| {
            mark.child(
                DrawnCheck::new()
                    .tone(DrawnCheckTone::Success)
                    .look(Look::new().size_full()),
            )
        })
}

struct ThinkingSpark {
    key: Key,
    label: SharedString,
    size: ThinkingSize,
    is_done: bool,
}

component!(ThinkingSpark);

impl ThinkingSpark {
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

impl RenderOnce for ThinkingSpark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gate = use_loop_gate(window, cx, !self.is_done);
        ThinkingStatus::new(self.label, self.size)
            .is_done(self.is_done)
            .can_loop(gate.can_loop)
            .child(spark_mark(self.size, self.is_done, gate))
    }
}

const AGENT: ThinkingDemoAgent = ThinkingDemoAgent {
    name: "Researcher",
    series: SeriesSlot::Three,
};

const STEPS: &[&str] = &[
    "Thinking",
    "Searching the sources",
    "Comparing the findings",
];

fn render_spark(state: IndicatorState) -> AnyElement {
    ThinkingSpark::new()
        .label(state.label)
        .is_done(state.is_done)
        .size(ThinkingSize::Lg)
        .into_any_element()
}

pub struct Loading03 {
    key: Key,
}

component!(Loading03);
ndekoui_gpui::default_new!(Loading03);

impl Loading03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ThinkingDemo::new(AGENT, STEPS, render_spark).done_label("Findings ready")
    }
}
