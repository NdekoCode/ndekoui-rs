use gpui::Hsla;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_moving_value, use_presence_list, use_row_presence,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;

use super::data::{PortType, type_series_of};
use super::layout::{GraphLayout, Orientation, PlacedWire, Point, wire_bend_of};
use super::session::Arrival;

pub type Bend = [Point; 4];

const WIRE_WIDTH: Pixels = px(2.0);

/// Room for the stroke around the curve.
const WIRE_MARGIN: f64 = 4.0;

const RESTING_OPACITY: f32 = 0.7;

const END_RADIUS: f64 = 5.0;

/// The end of a refused wire shakes from side to side.
const SHAKE_STOPS: [f64; 6] = [0.0, -4.0, 4.0, -3.0, 3.0, 0.0];

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

const SHAKE: Transition = Transition::tween(0.34, LINEAR);

const SETTLE: Transition = Transition::tween(0.5, CubicBezier::new(0.4, 0.0, 0.2, 1.0));

const DRAW: Transition = Transition::tween(0.5, EASE_OUT_STRONG);

const REACH: Transition = Transition::tween(0.45, EASE_OUT_STRONG);

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const LEAVE_TWEEN: Transition = Transition::tween(0.15, EASE_IN_OUT);

const LEAVE: PresenceMotion = PresenceMotion {
    initial: OPAQUE,
    animate: OPAQUE,
    exit: FADED,
    transition: LEAVE_TWEEN,
    delay: 0.0,
    exit_transition: LEAVE_TWEEN,
    exit_delay: 0.0,
};

pub fn type_color_of(port: PortType) -> Hsla {
    let slot = type_series_of(port);
    series_color_of(slot)
}

fn course_of(course: Transition, cx: &App) -> Transition {
    if prefers_reduced_motion(cx) {
        return Transition::Instant;
    }
    course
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
enum Ink {
    /// The part that is drawn, from the start of the wire.
    Drawn(f64),
    Dashed,
}

#[derive(Clone, Copy)]
struct Stroke {
    color: Hsla,
    ink: Ink,
}

/// A wire in a picture as large as itself, in the units of the plane.
fn wire_drawing(bend: Bend, stroke: Stroke) -> impl IntoElement {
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
        .stroke_width(WIRE_WIDTH);
    let line = paint::path(&path)
        .look(line)
        .attribute("stroke-linecap", "round");
    let line = match stroke.ink {
        Ink::Drawn(share) if share >= 1.0 => line,
        Ink::Drawn(share) => line
            .attribute("pathLength", 1)
            .attribute("stroke-dasharray", format!("{share} 1")),
        Ink::Dashed => line.attribute("stroke-dasharray", "4 5"),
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

struct WirePath {
    key: Key,
    wire: PlacedWire,
    orientation: Orientation,
}

component!(WirePath);

impl RenderOnce for WirePath {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            wire, orientation, ..
        } = self;

        let settle = course_of(SETTLE, cx);
        let draw = course_of(DRAW, cx);
        let settled = use_entrance(window, cx, &settle);
        let drawn = use_entrance(window, cx, &draw);

        let arrival = wire.link.arrival;
        let mut opacity = RESTING_OPACITY;
        if arrival != Arrival::Placed {
            let still_bright = 1.0 - settled as f32;
            opacity += (1.0 - RESTING_OPACITY) * still_bright;
        }
        let mut share = 1.0;
        if arrival == Arrival::Drawn {
            share = drawn;
        }
        let stroke = Stroke {
            color: type_color_of(wire.port_type).opacity(opacity),
            ink: Ink::Drawn(share),
        };
        wire_drawing(wire_bend_of(wire.from, wire.to, orientation), stroke)
    }
}

/// The wires of the pipeline, under its nodes.
pub fn wire_layer(layout: &GraphLayout, orientation: Orientation) -> Vec<AnyElement> {
    let paths = layout.wires.iter().map(|wire| {
        let arrival = wire.link.arrival as u8;
        let path = WirePath {
            key: Key::here(),
            wire: wire.clone(),
            orientation,
        };
        path.key(format!("{}:{arrival}", wire.id))
            .into_any_element()
    });
    paths.collect()
}

#[derive(Clone, Copy, PartialEq)]
pub struct HeldWire {
    pub bend: Bend,
    pub port_type: PortType,
}

#[derive(Clone, PartialEq)]
pub struct RefusedWire {
    pub id: u32,
    pub bend: Bend,
    pub end: Point,
}

/// How far the end is from its place, `progress` being the share of the shake that is over.
fn shake_at(progress: f64) -> f64 {
    let legs = SHAKE_STOPS.len() - 1;
    let place = progress * legs as f64;
    let leg = (place as usize).min(legs - 1);
    let share = EASE_OUT_STRONG.ease(place - leg as f64);
    let from = SHAKE_STOPS[leg];
    let to = SHAKE_STOPS[leg + 1];
    from + (to - from) * share
}

struct RefusedMark {
    key: Key,
    wire: RefusedWire,
    presence: PresenceRow,
}

component!(RefusedMark);

impl RenderOnce for RefusedMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { wire, presence, .. } = self;

        let presence = use_row_presence(window, cx, presence, LEAVE);
        let shake = course_of(SHAKE, cx);
        let shaken = use_entrance(window, cx, &shake);
        let across = shake_at(shaken);
        let destructive = theme().destructive;
        let stroke = Stroke {
            color: destructive,
            ink: Ink::Dashed,
        };
        let end_left = wire.end.x - END_RADIUS + across;
        let end_top = wire.end.y - END_RADIUS;
        let end = Look::new()
            .absolute()
            .left(px(end_left as f32))
            .top(px(end_top as f32))
            .size(px(END_RADIUS as f32 * 2.0))
            .rounded_full()
            .bg(destructive);
        let layer = Look::new()
            .pointer_events_none()
            .absolute()
            .top_0()
            .left_0();
        div()
            .look(cn([layer, presence.look()]))
            .child(wire_drawing(wire.bend, stroke))
            .child(div().look(end))
            .carried(presence)
    }
}

/// The wire the demonstration pulls. It reaches its node by itself.
struct DemoWire {
    key: Key,
    held: HeldWire,
}

component!(DemoWire);

impl RenderOnce for DemoWire {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { held, .. } = self;

        let reach = course_of(REACH, cx);
        let drawn = use_entrance(window, cx, &reach);
        let stroke = Stroke {
            color: type_color_of(held.port_type),
            ink: Ink::Drawn(drawn),
        };
        wire_drawing(held.bend, stroke)
    }
}

fn demo_wire(held: HeldWire) -> impl IntoElement {
    let [from, _, _, to] = held.bend;
    let key = format!("{},{}:{},{}", from.x, from.y, to.x, to.y);
    let wire = DemoWire {
        key: Key::here(),
        held,
    };
    wire.key(key)
}

/// The wire under the pointer.
fn live_wire(held: HeldWire) -> impl IntoElement {
    let stroke = Stroke {
        color: type_color_of(held.port_type),
        ink: Ink::Drawn(1.0),
    };
    wire_drawing(held.bend, stroke)
}

/// The wires on their way: the demonstrated one, the refused one and the one being pulled.
pub struct HeldLayer {
    key: Key,
    demo: Option<HeldWire>,
    refused: Option<RefusedWire>,
    live: Option<HeldWire>,
}

component!(HeldLayer);

impl HeldLayer {
    #[track_caller]
    pub fn new(
        demo: Option<HeldWire>,
        refused: Option<RefusedWire>,
        live: Option<HeldWire>,
    ) -> Self {
        Self {
            key: Key::here(),
            demo,
            refused,
            live,
        }
    }
}

impl RenderOnce for HeldLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            demo,
            refused,
            live,
            ..
        } = self;

        let refused_list: Vec<RefusedWire> = refused.into_iter().collect();
        let refused_rows = use_presence_list(
            window,
            cx,
            &refused_list,
            |wire: &RefusedWire| wire.id,
            PresenceMode::Sync,
        );
        let marks = refused_rows.rows().into_iter().map(|row| {
            let mark = RefusedMark {
                key: Key::here(),
                wire: row.item,
                presence: row.presence,
            };
            mark.key(row.key.to_string())
        });
        let layer = Look::new()
            .pointer_events_none()
            .absolute()
            .top_0()
            .left_0();
        div()
            .look(layer)
            .children(demo.map(demo_wire))
            .children(marks)
            .children(live.map(live_wire))
    }
}
