use gpui::Hsla;
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::paint;
use ndekoui_gpui::paint::mix;
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

use super::layout::{CanvasLayout, Orientation, OutputLabel, PlacedWire, Point, wire_bend_of};
use super::session::{Arrival, Wire};

const WIRE_WIDTH: Pixels = px(1.5);

const HELD_WIDTH: Pixels = px(2.0);

/// Room for the stroke around the curve.
const WIRE_MARGIN: f64 = 4.0;

/// From the top of a label to the line its letters stand on.
const LABEL_BASELINE: f64 = 9.5;

/// The wires follow the cards, which take as long to reach a cell.
const FOLLOW: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const TONE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const DRAW: Transition = Transition::tween(0.5, EASE_OUT_STRONG);

const REACH: Transition = Transition::tween(0.45, EASE_OUT_STRONG);

fn course_of(course: Transition, cx: &App) -> Transition {
    if prefers_reduced_motion(cx) {
        return Transition::Instant;
    }
    course
}

fn touches_step(wire: &Wire, step_id: Option<&'static str>) -> bool {
    let is_from = Some(wire.from) == step_id;
    let is_to = Some(wire.to) == step_id;
    is_from || is_to
}

/// Goes from 0 to 1 once the piece is on the screen.
#[track_caller]
fn use_entrance(window: &mut Window, cx: &mut App, course: &Transition) -> f64 {
    let has_entered = use_hook(window, cx, || CopyValue::new(false));
    let is_in = has_entered.get();
    let target = f64::from(u8::from(is_in));
    let share = use_moving_value(window, cx, target, course, 0.0);
    if !is_in {
        has_entered.set(true);
        window.request_animation_frame();
    }
    share
}

#[derive(Clone, Copy)]
struct Stroke {
    color: Hsla,
    width: Pixels,
    /// The part that is drawn, from the start of the wire.
    drawn: f64,
}

/// A wire in a picture as large as itself, in the units of the plane.
fn wire_drawing(bend: [Point; 4], stroke: Stroke) -> impl IntoElement {
    let [from, leave, arrive, to] = bend;
    let across = bend.map(|point| point.x);
    let down = bend.map(|point| point.y);
    let left = across.into_iter().fold(f64::MAX, f64::min) - WIRE_MARGIN;
    let right = across.into_iter().fold(f64::MIN, f64::max) + WIRE_MARGIN;
    let top = down.into_iter().fold(f64::MAX, f64::min) - WIRE_MARGIN;
    let bottom = down.into_iter().fold(f64::MIN, f64::max) + WIRE_MARGIN;
    let width = right - left;
    let height = bottom - top;
    let view_box = format!("{left} {top} {width} {height}");
    let path = format!(
        "M {} {} C {} {}, {} {}, {} {}",
        from.x, from.y, leave.x, leave.y, arrive.x, arrive.y, to.x, to.y
    );
    let line = Look::new()
        .fill_none()
        .stroke(stroke.color)
        .stroke_width(stroke.width);
    let line = paint::path(&path)
        .look(line)
        .attribute("stroke-linecap", "round");
    let is_whole = stroke.drawn >= 1.0;
    let line = match is_whole {
        true => line,
        false => line
            .attribute("pathLength", 1)
            .attribute("stroke-dasharray", format!("{} 1", stroke.drawn)),
    };
    let place = Look::new()
        .pointer_events_none()
        .absolute()
        .left(px(left as f32))
        .top(px(top as f32))
        .w(px(width as f32))
        .h(px(height as f32));
    paint::vector_in(&view_box).look(place).shape(line)
}

#[track_caller]
fn use_moving_point(
    window: &mut Window,
    cx: &mut App,
    target: Point,
    course: &Transition,
) -> Point {
    Point {
        x: use_moving_value(window, cx, target.x, course, 0.0),
        y: use_moving_value(window, cx, target.y, course, 0.0),
    }
}

struct WirePath {
    key: Key,
    wire: PlacedWire,
    orientation: Orientation,
    is_lit: bool,
}

component!(WirePath);

impl RenderOnce for WirePath {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            wire,
            orientation,
            is_lit,
            ..
        } = self;

        let follow = course_of(FOLLOW, cx);
        let tone = course_of(TONE, cx);
        let draw = course_of(DRAW, cx);
        let from = use_moving_point(window, cx, wire.from, &follow);
        let to = use_moving_point(window, cx, wire.to, &follow);
        let lit = use_moving_value(window, cx, f64::from(u8::from(is_lit)), &tone, 0.0);
        let landed = use_entrance(window, cx, &tone);
        let drawn = use_entrance(window, cx, &draw);

        let primary = theme().primary;
        let resting = theme().foreground.opacity(0.3);
        let mut color = mix(primary.opacity(0.7), resting, lit as f32);
        let mut share = 1.0;
        let is_new = wire.link.arrival != Arrival::Placed;
        if is_new {
            color = mix(color, primary, landed as f32);
        }
        if wire.link.arrival == Arrival::Drawn {
            share = drawn;
        }
        let bend = wire_bend_of(from, to, orientation);
        let stroke = Stroke {
            color,
            width: WIRE_WIDTH,
            drawn: share,
        };
        wire_drawing(bend, stroke)
    }
}

fn label_view_of(label: &OutputLabel) -> impl IntoElement {
    let top = label.y - LABEL_BASELINE;
    div()
        .look(
            Look::new()
                .pointer_events_none()
                .absolute()
                .left(px(label.x as f32))
                .top(px(top as f32))
                .text_size(px(10.0))
                .line_height(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme().muted_foreground)
                .whitespace_nowrap(),
        )
        .child(label.text)
}

/// The wires of the flow, under its cards, with the word of each way out of a condition.
pub fn wire_layer(
    layout: &CanvasLayout,
    orientation: Orientation,
    selected_id: Option<&'static str>,
) -> Vec<AnyElement> {
    let mut layer = Vec::new();
    for wire in &layout.wires {
        let key = format!("{}:{}", wire.id, wire.link.to);
        let path = WirePath {
            key: Key::here(),
            wire: wire.clone(),
            orientation,
            is_lit: touches_step(&wire.link, selected_id),
        };
        layer.push(path.key(key).into_any_element());
    }
    for label in &layout.labels {
        layer.push(label_view_of(label).into_any_element());
    }
    layer
}

/// The wire the demonstration pulls. It reaches its step by itself.
struct DemoWire {
    key: Key,
    bend: [Point; 4],
}

component!(DemoWire);

impl RenderOnce for DemoWire {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reach = course_of(REACH, cx);
        let drawn = use_entrance(window, cx, &reach);
        let stroke = Stroke {
            color: theme().primary,
            width: HELD_WIDTH,
            drawn,
        };
        wire_drawing(self.bend, stroke)
    }
}

pub fn demo_wire(bend: [Point; 4]) -> impl IntoElement {
    let [from, _, _, to] = bend;
    let key = format!("{},{}:{},{}", from.x, from.y, to.x, to.y);
    let wire = DemoWire {
        key: Key::here(),
        bend,
    };
    wire.key(key)
}

/// The wire under the pointer.
pub fn live_wire(bend: [Point; 4]) -> impl IntoElement {
    let stroke = Stroke {
        color: theme().primary,
        width: HELD_WIDTH,
        drawn: 1.0,
    };
    wire_drawing(bend, stroke)
}
