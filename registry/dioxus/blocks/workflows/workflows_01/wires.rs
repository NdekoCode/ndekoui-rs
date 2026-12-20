use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::layout::{CanvasLayout, PlacedWire};
use super::session::{Arrival, Wire};

const LAYER: &str = "pointer-events-none absolute top-0 left-0 size-px overflow-visible";

/// Where the browser can ease a path, a wire follows its step when the step moves along the grid.
const WIRE: &str = "fill-none stroke-[1.5px] transition-[d,stroke] duration-[150ms,300ms] ease-(--ease-out-strong) [stroke-linecap:round]";

/// A wire that has just been made shows in the brand colour, then settles among the others.
const LANDED: &str = "starting:stroke-primary";

const HELD: &str = "fill-none stroke-primary stroke-2 [stroke-linecap:round]";

/// The stroke's dashes at `pathLength: 0`, as motion writes them.
const NOT_DRAWN: &str = "0 1";

/// The stroke's dashes at `pathLength: 1`.
const DRAWN: &str = "1 1";

/// `DRAW`: the dashes move over 0.5 seconds on `EASE_OUT_STRONG`, beside the path and the stroke
/// that the class eases.
const DRAW: &str = "transition-property:d, stroke, stroke-dasharray;transition-duration:150ms, 300ms, 500ms;transition-timing-function:var(--ease-out-strong), var(--ease-out-strong), cubic-bezier(0.23, 1, 0.32, 1)";

/// `REACH`: the dashes move over 0.45 seconds, on `EASE_OUT_STRONG`.
const REACH: &str = "transition:stroke-dasharray 450ms cubic-bezier(0.23, 1, 0.32, 1)";

fn tone_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "stroke-primary/70";
    }
    "stroke-foreground/30"
}

fn landed_of(has_landed: bool) -> &'static str {
    if has_landed {
        return LANDED;
    }
    ""
}

fn touches_step(wire: &Wire, step_id: Option<&'static str>) -> bool {
    let is_from = Some(wire.from) == step_id;
    let is_to = Some(wire.to) == step_id;
    is_from || is_to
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

fn drawn_style_of(look: Look, draw: &'static str) -> Option<&'static str> {
    if look == Look::Drawing {
        return Some(draw);
    }
    None
}

/// A stroke that draws itself once it mounts, as motion's `pathLength` from 0 to 1. Reduced motion
/// shows it drawn.
#[component]
fn DrawnPath(path: String, class: String, draw: &'static str) -> Element {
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
    let style = drawn_style_of(current, draw);
    rsx! {
        path {
            onmounted: move |event| element.set(Some(event.data())),
            "d": "{path}",
            style,
            class,
            "pathLength": "1",
            "stroke-dashoffset": "0",
            "stroke-dasharray": dashes,
        }
    }
}

/// Only a wire made from a menu draws itself: one let go by a hand is already where it lands.
#[component]
fn WirePath(wire: PlacedWire, is_lit: bool) -> Element {
    let tone = tone_of(is_lit);
    if wire.link.arrival == Arrival::Drawn {
        let class = cn(&[WIRE, LANDED, tone]);
        return rsx! {
            DrawnPath { path: wire.path, class, draw: DRAW }
        };
    }
    let has_landed = wire.link.arrival == Arrival::Dropped;
    let landed = landed_of(has_landed);
    let class = cn(&[WIRE, landed, tone]);
    rsx! {
        path { "d": "{wire.path}", class }
    }
}

/// The wires between the steps, lit where they touch the selected one, and Yes and No where each
/// leaves a condition.
#[component]
pub fn WireLayer(layout: CanvasLayout, selected_id: Option<&'static str>) -> Element {
    rsx! {
        svg { "aria-hidden": "true", class: LAYER,
            for wire in layout.wires {
                WirePath {
                    key: "{wire.id}:{wire.link.to}",
                    is_lit: touches_step(&wire.link, selected_id),
                    wire: wire.clone(),
                }
            }
            for label in layout.labels {
                text {
                    key: "{label.id}",
                    "x": "{label.x}",
                    "y": "{label.y}",
                    class: "fill-muted-foreground text-[10px] font-medium",
                    "{label.text}"
                }
            }
        }
    }
}

/// The wire a pointer holds. Only this path draws again while the pointer moves.
#[component]
fn LivePath(live: ReadSignal<Option<String>>) -> Element {
    let Some(path) = live() else {
        return rsx! {
            path { class: HELD }
        };
    };
    rsx! {
        path { "d": "{path}", class: HELD }
    }
}

/// The wire the demonstration holds out, from its port to the step it aims at, and the wire a
/// pointer holds.
#[component]
pub fn HeldLayer(demo_path: Option<String>, live: ReadSignal<Option<String>>) -> Element {
    rsx! {
        svg { "aria-hidden": "true", class: LAYER,
            // Keyed on its path: another aim draws a new wire.
            for path in demo_path {
                DrawnPath {
                    key: "{path}",
                    path: path.clone(),
                    class: HELD.to_string(),
                    draw: REACH,
                }
            }
            LivePath { live }
        }
    }
}
