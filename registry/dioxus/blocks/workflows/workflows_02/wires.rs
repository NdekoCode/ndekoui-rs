use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// Where `SHAKE_END` takes the mark of the refused wire.
const MARK_SLOT: &str = "__MARK__";

/// `SHAKEN` over `SHAKE`: the end of a refused wire moves four pixels each way, then back, in
/// 0.34 seconds, each step on `EASE_OUT_STRONG`. A script plays it, since Dioxus desktop and
/// mobile run Rust outside the page.
const SHAKE_END: &str = r#"
const ease = "cubic-bezier(0.23, 1, 0.32, 1)";
const frames = [
  { transform: "translateX(0px)", easing: ease },
  { transform: "translateX(-4px)", easing: ease },
  { transform: "translateX(4px)", easing: ease },
  { transform: "translateX(-3px)", easing: ease },
  { transform: "translateX(3px)", easing: ease },
  { transform: "translateX(0px)" },
];
const end = document.querySelector(`[data-ndekoui-presence="${__MARK__}"] > circle`);
end?.animate(frames, { duration: 340 });
"#;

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

/// A stroke that draws itself once it mounts, as motion's `pathLength` from 0 to 1. Reduced motion
/// shows it drawn.
#[component]
fn DrawnPath(path: String, stroke: String, class: &'static str, draw: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first_look = first_look_of(*should_reduce_motion.peek());
    let mut look = use_signal(|| first_look);
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    // Effects run once the page has the render, and never on the server. Reading the stroke's box
    // makes the page take its first look, so the next one moves from it.
    use_effect(move || {
        let Some(mounted) = element() else {
            return;
        };
        if *should_reduce_motion.peek() {
            look.set(Look::Drawn);
            return;
        }
        spawn(async move {
            let _ = mounted.get_client_rect().await;
            look.set(Look::Drawing);
        });
    });
    let current = look();
    let dashes = dashes_of(current);
    let style = drawn_style_of(&stroke, current, draw);
    rsx! {
        path {
            onmounted: move |event| element.set(Some(event.data())),
            "d": "{path}",
            style: "{style}",
            class,
            "pathLength": "1",
            "stroke-dashoffset": "0",
            "stroke-dasharray": dashes,
        }
    }
}

/// Only a wire made from a menu draws itself: one let go by a hand is already where it lands.
#[component]
fn WirePath(wire: PlacedWire) -> Element {
    let stroke = stroke_style_of(wire.port_type);
    let is_drawn = wire.link.arrival == Arrival::Drawn;
    let class = wire_class_of(wire.link.arrival);
    if is_drawn {
        return rsx! {
            DrawnPath {
                path: wire.path,
                stroke,
                class: SETTLING_WIRE,
                draw: DRAW,
            }
        };
    }
    rsx! {
        path { "d": "{wire.path}", style: "{stroke}", class }
    }
}

#[component]
pub fn WireLayer(layout: GraphLayout) -> Element {
    rsx! {
        svg { "aria-hidden": "true", class: LAYER,
            for wire in layout.wires {
                WirePath { key: "{wire.id}", wire: wire.clone() }
            }
        }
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
fn RefusedMark(wire: RefusedWire, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, LEAVE);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run once the page has the render, and never on the server. The mark comes once the
    // group has mounted.
    use_effect(move || {
        let Some(mark) = presence.mark() else {
            return;
        };
        if *should_reduce_motion.peek() {
            return;
        }
        let mark = format!("{mark:?}");
        let source = SHAKE_END.replace(MARK_SLOT, &mark);
        let _ = document::eval(&source);
    });
    rsx! {
        g {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            path { "d": "{wire.path}", class: REFUSED_WIRE }
            circle {
                "cx": "{wire.end.x}",
                "cy": "{wire.end.y}",
                "r": "5",
                class: "fill-destructive",
            }
        }
    }
}

/// The wire a pointer holds. Only this path draws again while the pointer moves.
#[component]
fn LivePath(live: ReadSignal<Option<HeldWire>>) -> Element {
    let Some(held) = live() else {
        return rsx! {
            path { class: WIRE }
        };
    };
    let stroke = stroke_style_of(held.port_type);
    rsx! {
        path { "d": "{held.path}", style: "{stroke}", class: WIRE }
    }
}

/// The wire the demonstration holds out, from its port to the node it aims at; a refused wire;
/// and the wire a pointer holds.
#[component]
pub fn HeldLayer(
    demo: Option<HeldWire>,
    refused: Option<RefusedWire>,
    live: ReadSignal<Option<HeldWire>>,
) -> Element {
    let refused_list: Vec<RefusedWire> = refused.into_iter().collect();
    let refused_rows = use_presence_list(
        &refused_list,
        |wire: &RefusedWire| wire.id,
        PresenceMode::Sync,
    );
    let rows = refused_rows.rows();
    rsx! {
        svg { "aria-hidden": "true", class: LAYER,
            // Keyed on its path: another aim draws a new wire.
            for held in demo {
                DrawnPath {
                    key: "{held.path}",
                    path: held.path.clone(),
                    stroke: stroke_style_of(held.port_type),
                    class: WIRE,
                    draw: REACH,
                }
            }
            for row in rows {
                RefusedMark {
                    key: "{row.key}",
                    wire: row.item,
                    presence: row.presence,
                }
            }
            LivePath { live }
        }
    }
}
