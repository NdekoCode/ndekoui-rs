use leptos::prelude::*;
use leptos::svg::{Circle, Path};
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::agent_run::series_color_of;

use super::data::{PortType, type_series_of};
use super::layout::{GraphLayout, PlacedWire, Point};
use super::session::Arrival;

const LAYER: &str = "pointer-events-none absolute top-0 left-0 size-px overflow-visible";

const WIRE: &str = "fill-none stroke-2 [stroke-linecap:round]";

/// `cn(WIRE, 'opacity-70')`: a wire at rest among the others.
const RESTING_WIRE: &str = "fill-none stroke-2 [stroke-linecap:round] opacity-70";

/// `cn(WIRE, SETTLING)`: a wire that has just been made shows at full strength, then settles
/// among the others.
const SETTLING_WIRE: &str = "fill-none stroke-2 [stroke-linecap:round] opacity-70 transition-opacity duration-500 starting:opacity-100";

const REFUSED_WIRE: &str =
    "fill-none stroke-2 [stroke-linecap:round] stroke-destructive [stroke-dasharray:4_5]";

/// The stroke's dashes at `pathLength: 0`, as motion writes them.
const NOT_DRAWN: &str = "0 1";

/// The stroke's dashes at `pathLength: 1`.
const DRAWN: &str = "1 1";

/// `DRAW`: the dashes move over the 0.5 seconds the class gives, on `EASE_OUT_STRONG`, beside
/// the opacity the class settles.
const DRAW: &str = "transition-property:opacity, stroke-dasharray;transition-timing-function:var(--default-transition-timing-function), cubic-bezier(0.23, 1, 0.32, 1)";

/// `REACH`: the dashes move over 0.45 seconds, on `EASE_OUT_STRONG`.
const REACH: &str = "transition:stroke-dasharray 450ms cubic-bezier(0.23, 1, 0.32, 1)";

/// `SHAKEN` over `SHAKE`: four pixels each way, then back, in 0.34 seconds, each step on
/// `EASE_OUT_STRONG`.
const SHAKEN_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(-4px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(4px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(-3px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(3px)","easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"transform":"translateX(0px)"}]"#;

const SHAKE_TIMING: &str = r#"{"duration":340}"#;

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// motion's tween of `{ duration: 0.15 }`.
const LEAVE_TWEEN: Transition = Transition::tween(0.15, EASE_IN_OUT);

/// `LEAVE`: a refused wire comes in as it is, and fades as it goes.
const LEAVE: PresenceMotion = PresenceMotion {
    initial: OPAQUE,
    animate: OPAQUE,
    exit: FADED,
    transition: LEAVE_TWEEN,
    delay: 0.0,
    exit_transition: LEAVE_TWEEN,
    exit_delay: 0.0,
};

pub fn type_color_of(port: PortType) -> &'static str {
    let slot = type_series_of(port);
    series_color_of(slot)
}

fn stroke_style_of(port: PortType) -> String {
    let color = type_color_of(port);
    format!("stroke:{color}")
}

/// Where a drawn stroke stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    NotDrawn,
    Drawing,
    Drawn,
}

/// Reduced motion shows the stroke drawn from the start.
fn first_look_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::Drawn;
    }
    Look::NotDrawn
}

fn dashes_of(look: Look) -> &'static str {
    if look == Look::NotDrawn {
        return NOT_DRAWN;
    }
    DRAWN
}

fn drawn_style_of(stroke: &str, look: Look, draw: &str) -> String {
    if look == Look::Drawing {
        return format!("{stroke};{draw}");
    }
    stroke.to_string()
}

fn wire_class_of(arrival: Arrival) -> &'static str {
    if arrival == Arrival::Placed {
        return RESTING_WIRE;
    }
    SETTLING_WIRE
}

fn wire_of(layout: &GraphLayout, id: &str) -> Option<PlacedWire> {
    let found = layout.wires.iter().find(|wire| wire.id == id)?;
    Some(found.clone())
}

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

/// A stroke that draws itself once it mounts, as motion's `pathLength` from 0 to 1. Reduced motion
/// shows it drawn.
#[component]
fn DrawnPath(
    #[prop(into)] path: Signal<String>,
    #[prop(into)] stroke: Signal<String>,
    class: &'static str,
    draw: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first_look = first_look_of(should_reduce_motion.get_untracked());
    let look = RwSignal::new(first_look);
    let node = NodeRef::<Path>::new();
    // Effects run after mount, and never on the server. Reading the stroke's box makes the page
    // take its first look, so the next one moves from it.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        if should_reduce_motion.get_untracked() {
            look.set(Look::Drawn);
            return;
        }
        let _ = element.get_bounding_client_rect();
        look.set(Look::Drawing);
    });
    let dashes = move || dashes_of(look.get());
    let style = move || {
        let current = stroke.get();
        drawn_style_of(&current, look.get(), draw)
    };
    view! {
        <path
            node_ref=node
            d=path
            style=style
            class=class
            pathLength="1"
            stroke-dashoffset="0"
            stroke-dasharray=dashes
        ></path>
    }
}

/// Only a wire made from a menu draws itself: one let go by a hand is already where it lands. It
/// follows its wire in the layout, and keeps the last one it drew while the row goes.
#[component]
fn WirePath(wire: PlacedWire, layout: Signal<GraphLayout>) -> impl IntoView {
    let id = wire.id.clone();
    let current = Memo::new(move |last: Option<&PlacedWire>| {
        let found = layout.with(|layout| wire_of(layout, &id));
        let kept = last.cloned().unwrap_or_else(|| wire.clone());
        found.unwrap_or(kept)
    });
    let is_drawn = Memo::new(move |_| current.with(|wire| wire.link.arrival == Arrival::Drawn));
    let path = Signal::derive(move || current.with(|wire| wire.path.clone()));
    let stroke = Signal::derive(move || current.with(|wire| stroke_style_of(wire.port_type)));
    let class = move || current.with(|wire| wire_class_of(wire.link.arrival));
    move || {
        if is_drawn.get() {
            return view! { <DrawnPath path=path stroke=stroke class=SETTLING_WIRE draw=DRAW /> }
                .into_any();
        }
        view! { <path d=path style=stroke class=class></path> }.into_any()
    }
}

#[component]
pub fn WireLayer(#[prop(into)] layout: Signal<GraphLayout>) -> impl IntoView {
    let wires = move || layout.with(|layout| layout.wires.clone());
    view! {
        <svg aria-hidden="true" class=LAYER>
            <For each=wires key=|wire| wire.id.clone() let:wire>
                <WirePath wire=wire layout=layout />
            </For>
        </svg>
    }
}

#[derive(Clone, PartialEq)]
pub struct HeldWire {
    pub path: String,
    pub port_type: PortType,
}

#[derive(Clone, PartialEq)]
pub struct RefusedWire {
    pub id: u32,
    pub path: String,
    pub end: Point,
}

/// A wire that was refused: it stays a moment, its end shakes once, then it leaves.
#[component]
fn RefusedMark(wire: RefusedWire, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, LEAVE);
    let should_reduce_motion = use_prefers_reduced_motion();
    let end = NodeRef::<Circle>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = end.get() else {
            return;
        };
        if should_reduce_motion.get_untracked() {
            return;
        }
        animate(&element, SHAKEN_KEYFRAMES, SHAKE_TIMING);
    });
    view! {
        <g style=move || presence.style() node_ref=presence.node()>
            <path d=wire.path class=REFUSED_WIRE></path>
            <circle node_ref=end cx=wire.end.x cy=wire.end.y r="5" class="fill-destructive"></circle>
        </g>
    }
}

/// The wire the demonstration holds out, from its port to the node it aims at; a refused wire;
/// and the wire a pointer holds, whose path is written to the element on every move, never
/// rendered.
#[component]
pub fn HeldLayer(
    #[prop(into)] demo: Signal<Option<HeldWire>>,
    #[prop(into)] refused: Signal<Option<RefusedWire>>,
    live: NodeRef<Path>,
) -> impl IntoView {
    let refused_list = Signal::derive(move || {
        let wire = refused.get();
        wire.into_iter().collect::<Vec<_>>()
    });
    let refused_rows = use_presence_list(
        refused_list,
        |wire: &RefusedWire| wire.id,
        PresenceMode::Sync,
    );
    // Keyed on its path: another aim draws a new wire.
    let demo_wire = move || {
        let held = demo.get()?;
        let stroke = stroke_style_of(held.port_type);
        let drawn = view! { <DrawnPath path=held.path stroke=stroke class=WIRE draw=REACH /> };
        Some(drawn)
    };
    view! {
        <svg aria-hidden="true" class=LAYER>
            {demo_wire}
            <For each=move || refused_rows.rows() key=|row| row.key let:row>
                <RefusedMark wire=row.item presence=row.presence />
            </For>
            <path node_ref=live class=WIRE></path>
        </svg>
    }
}
