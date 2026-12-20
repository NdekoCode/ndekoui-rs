use leptos::prelude::*;
use leptos::svg::Path;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::layout::{CanvasLayout, OutputLabel, PlacedWire};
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

/// `DRAW`: the dashes move over 0.5 seconds on `EASE_OUT_STRONG`, beside the path and the colour
/// the class eases.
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

/// The key React gives a wire: its way out and the step it reaches.
fn key_of(wire: &PlacedWire) -> String {
    format!("{}:{}", wire.id, wire.link.to)
}

fn wire_of(layout: &CanvasLayout, key: &str) -> Option<PlacedWire> {
    let found = layout.wires.iter().find(|wire| key_of(wire) == key)?;
    Some(found.clone())
}

/// A stroke that draws itself once it mounts, as motion's `pathLength` from 0 to 1. Reduced motion
/// shows it drawn.
#[component]
fn DrawnPath(
    #[prop(into)] path: Signal<String>,
    #[prop(into)] class: Signal<String>,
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
    let style = move || drawn_style_of(look.get(), draw);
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
fn WirePath(
    wire: PlacedWire,
    layout: Signal<CanvasLayout>,
    selected_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let key = key_of(&wire);
    let current = Memo::new(move |last: Option<&PlacedWire>| {
        let found = layout.with(|layout| wire_of(layout, &key));
        let kept = last.cloned().unwrap_or_else(|| wire.clone());
        found.unwrap_or(kept)
    });
    let is_drawn = Memo::new(move |_| current.with(|wire| wire.link.arrival == Arrival::Drawn));
    let path = Signal::derive(move || current.with(|wire| wire.path.clone()));
    let tone = move || {
        let selected = selected_id.get();
        let is_lit = current.with(|wire| touches_step(&wire.link, selected));
        tone_of(is_lit)
    };
    let drawn_class = Signal::derive(move || cn(&[WIRE, LANDED, tone()]));
    let class = move || {
        let has_landed = current.with(|wire| wire.link.arrival == Arrival::Dropped);
        let landed = landed_of(has_landed);
        cn(&[WIRE, landed, tone()])
    };
    move || {
        if is_drawn.get() {
            return view! { <DrawnPath path=path class=drawn_class draw=DRAW /> }.into_any();
        }
        view! { <path d=path class=class></path> }.into_any()
    }
}

#[component]
pub fn WireLayer(
    #[prop(into)] layout: Signal<CanvasLayout>,
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let wires = move || layout.with(|layout| layout.wires.clone());
    // The labels move with their step, so they are drawn again with the layout.
    let labels = move || {
        let labels = layout.with(|layout| layout.labels.clone());
        let texts = labels.into_iter().map(label_text_of);
        texts.collect_view()
    };
    view! {
        <svg aria-hidden="true" class=LAYER>
            <For each=wires key=key_of let:wire>
                <WirePath wire=wire layout=layout selected_id=selected_id />
            </For>
            {labels}
        </svg>
    }
}

fn label_text_of(label: OutputLabel) -> impl IntoView {
    view! {
        <text x=label.x y=label.y class="fill-muted-foreground text-[10px] font-medium">
            {label.text}
        </text>
    }
}

/// The wire the demonstration holds out, from its port to the step it aims at, and the wire a
/// pointer holds, whose path is written to the element on every move, never rendered.
#[component]
pub fn HeldLayer(
    #[prop(into)] demo_path: Signal<Option<String>>,
    live: NodeRef<Path>,
) -> impl IntoView {
    // Keyed on its path: another aim draws a new wire.
    let demo_wire = move || {
        let path = demo_path.get()?;
        let drawn = view! { <DrawnPath path=path class=HELD.to_string() draw=REACH /> };
        Some(drawn)
    };
    view! {
        <svg aria-hidden="true" class=LAYER>
            {demo_wire}
            <path node_ref=live class=HELD></path>
        </svg>
    }
}
