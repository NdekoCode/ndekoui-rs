use std::collections::BTreeMap;

use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::layout::{FlowEdge, FlowLayout, Point, length_of};
use super::run::{Run, StepStatus, TRAVEL_MS};

#[derive(Clone, Copy, PartialEq, Eq)]
enum EdgeTone {
    Idle,
    Taken,
    LeftOut,
}

fn tone_class_of(tone: EdgeTone) -> &'static str {
    match tone {
        EdgeTone::Idle => "opacity-100",
        EdgeTone::Taken => "opacity-100",
        EdgeTone::LeftOut => "opacity-35",
    }
}

/// The stroke shows from its first point to its last, once: the path is one dash that slides into place.
const DRAWN: &str = "[stroke-dasharray:1] [stroke-dashoffset:0] transition-[stroke-dashoffset] ease-linear starting:[stroke-dashoffset:1]";

/// An edge whose route changed comes back in place with a fade, while the steps travel to their new places.
const REDRAWN: &str = "transition-opacity delay-150 duration-300 starting:opacity-0";

fn label_tone_of(tone: EdgeTone) -> &'static str {
    match tone {
        EdgeTone::Idle => "bg-background text-muted-foreground ring-border",
        EdgeTone::Taken => {
            "bg-[color-mix(in_oklab,var(--primary)_10%,var(--background))] text-primary-ink ring-primary/40"
        }
        EdgeTone::LeftOut => "bg-background text-muted-foreground ring-border opacity-50",
    }
}

fn is_stopped(status: Option<StepStatus>) -> bool {
    let is_skipped = status == Some(StepStatus::Skipped);
    let is_denied = status == Some(StepStatus::Denied);
    is_skipped || is_denied
}

/// An edge is left out when the run never came to it: its step was skipped, or its branch took another output.
fn is_left_out(run: &Run, edge: &FlowEdge) -> bool {
    let from_status = run.steps.get(&edge.from_id).map(|step_run| step_run.status);
    if is_stopped(from_status) {
        return true;
    }
    let Some(output_id) = &edge.output_id else {
        return false;
    };
    let Some(choice) = run.choices.get(&edge.from_id) else {
        return false;
    };
    choice != output_id
}

fn tone_of(run: &Run, edge: &FlowEdge) -> EdgeTone {
    if run.taken.contains(&edge.id) {
        return EdgeTone::Taken;
    }
    if is_left_out(run, edge) {
        return EdgeTone::LeftOut;
    }
    EdgeTone::Idle
}

fn entrance_of(is_new: bool, is_redrawn: bool) -> String {
    if is_new {
        return cn(&[DRAWN, "duration-500"]);
    }
    if is_redrawn {
        return REDRAWN.to_string();
    }
    String::new()
}

/// Only the run fills an edge. An edge an edit draws again while it is taken shows its colour with the redraw.
fn fill_entrance_of(is_fill_inherited: bool) -> &'static str {
    if is_fill_inherited {
        return REDRAWN;
    }
    DRAWN
}

/// Drawn again only when its own tone or route changes: a beat of the run touches one or two edges.
#[component]
fn EdgePath(
    edge: FlowEdge,
    #[prop(into)] tone: Signal<EdgeTone>,
    #[prop(into)] is_new: Signal<bool>,
    #[prop(into)] is_redrawn: Signal<bool>,
) -> impl IntoView {
    let is_taken = Signal::derive(move || tone.get() == EdgeTone::Taken);
    // Taken when it was first drawn, until the run lets go of it.
    let is_fill_inherited = Memo::new(move |previous: Option<&bool>| {
        let is_taken_now = is_taken.get();
        let was_inherited = previous.copied().unwrap_or(is_taken_now);
        was_inherited && is_taken_now
    });
    let group_class = move || cn(&["transition-opacity duration-300", tone_class_of(tone.get())]);
    let base_class = move || {
        let entrance = entrance_of(is_new.get(), is_redrawn.get());
        cn(&["stroke-foreground/25", &entrance])
    };
    let fill_class = move || cn(&["stroke-primary", fill_entrance_of(is_fill_inherited.get())]);
    let path = StoredValue::new(edge.path);
    let fill_style = format!("transition-duration:{TRAVEL_MS}ms");
    view! {
        <g class=group_class fill="none">
            <path d=path.get_value() pathLength="1" stroke-width="1.5" class=base_class />
            <Show when=move || is_taken.get()>
                <path
                    d=path.get_value()
                    pathLength="1"
                    stroke-width="2"
                    style=fill_style.clone()
                    class=fill_class
                />
            </Show>
        </g>
    }
}

/// An output whose name was erased still has to read as an output.
fn shown_label_of(label: &str) -> String {
    if label.trim().is_empty() {
        return "Unnamed".to_string();
    }
    label.to_string()
}

/// The label hangs from a point without size, so centring it never widens the plane.
#[component]
fn EdgeLabel(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] at: Signal<Point>,
    #[prop(into)] tone: Signal<EdgeTone>,
) -> impl IntoView {
    let anchor_style = move || {
        let point = at.get();
        format!("translate:{}px {}px", point.x, point.y)
    };
    let chip_class = move || {
        let base = "hairline-ring absolute top-0 left-0 flex h-[18px] max-w-44 -translate-x-1/2 -translate-y-1/2 items-center rounded-md px-1.5 text-[11px] font-medium whitespace-nowrap transition-[color,background-color,opacity] duration-300";
        cn(&[base, label_tone_of(tone.get())])
    };
    let text = move || label.with(|label| shown_label_of(label));
    view! {
        <span
            class="absolute top-0 left-0 size-0 transition-[translate] duration-300 ease-(--ease-out-strong)"
            style=anchor_style
        >
            <span class=chip_class>
                <span class="truncate">{text}</span>
            </span>
        </span>
    }
}

/// The share of the way reached at each corner of an edge, so the dot keeps one speed along all of it.
fn shares_of(points: &[Point]) -> Vec<f64> {
    let total = length_of(points);
    let mut shares = vec![0.0];
    let mut travelled = 0.0;
    for index in 1..points.len() {
        let side = [points[index - 1], points[index]];
        travelled += length_of(&side);
        let share = travelled / total;
        shares.push(share);
    }
    shares
}

const DOT_FADE: [f64; 4] = [0.0, 1.0, 1.0, 0.0];

const DOT_FADE_TIMES: [f64; 4] = [0.0, 0.12, 0.85, 1.0];

fn place_of(point: Point) -> String {
    format!("translateX({}px) translateY({}px)", point.x, point.y)
}

/// The route as `element.animate` keyframes: one corner each, at the share of the way it sits.
fn glide_keyframes_of(points: &[Point]) -> String {
    let shares = shares_of(points);
    let mut frames = Vec::new();
    for (point, share) in points.iter().zip(shares) {
        let place = place_of(*point);
        frames.push(format!(r#"{{"transform":"{place}","offset":{share}}}"#));
    }
    format!("[{}]", frames.join(","))
}

fn fade_keyframes() -> String {
    let mut frames = Vec::new();
    for (opacity, offset) in DOT_FADE.iter().zip(DOT_FADE_TIMES) {
        frames.push(format!(r#"{{"opacity":{opacity},"offset":{offset}}}"#));
    }
    format!("[{}]", frames.join(","))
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

/// One dot goes along the edge the run just took, once. It moves with a transform and leaves no loop
/// behind. It keeps the route of that moment: an edit that moves the edge later does not send it again.
#[component]
fn TravelDot(edge: FlowEdge) -> impl IntoView {
    let dot = NodeRef::<Span>::new();
    let points = edge.points;
    let first = points[0];
    let start_style = format!("transform:{};opacity:0", place_of(first));
    let glide = glide_keyframes_of(&points);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = dot.get() else {
            return;
        };
        let glide_timing = format!(r#"{{"duration":{TRAVEL_MS},"easing":"linear","fill":"both"}}"#);
        let fade_timing =
            format!(r#"{{"duration":{TRAVEL_MS},"easing":"ease-in-out","fill":"both"}}"#);
        animate(&element, &glide, &glide_timing);
        animate(&element, &fade_keyframes(), &fade_timing);
    });
    view! {
        <span
            node_ref=dot
            aria-hidden="true"
            style=start_style
            class="bg-primary pointer-events-none absolute top-0 left-0 -mt-1 -ml-1 size-2 rounded-full"
        />
    }
}

fn touches(edge: &FlowEdge, step_id: Option<&str>) -> bool {
    let Some(step_id) = step_id else {
        return false;
    };
    let is_from = edge.from_id == step_id;
    let is_to = edge.to_id.as_deref() == Some(step_id);
    is_from || is_to
}

fn can_travel(edge: Option<&FlowEdge>) -> bool {
    let Some(edge) = edge else {
        return false;
    };
    length_of(&edge.points) > 0.0
}

fn edge_in(layout: &FlowLayout, id: &str) -> Option<FlowEdge> {
    let found = layout.edges.iter().find(|edge| edge.id == id);
    found.cloned()
}

fn dot_key_of(run: &Run) -> (u32, usize) {
    (run.token, run.taken.len())
}

fn last_taken_of(layout: &FlowLayout, run: &Run) -> Option<FlowEdge> {
    let last_id = run.taken.last()?;
    edge_in(layout, last_id)
}

/// The edges of the outputs that carry a label, by id.
fn labelled_ids_of(layout: &FlowLayout, labels: &BTreeMap<String, String>) -> Vec<String> {
    let labelled = layout.edges.iter().filter(|edge| {
        let has_label = labels.contains_key(&edge.id);
        has_label && edge.label_at.is_some()
    });
    labelled.map(|edge| edge.id.clone()).collect()
}

/// The edges of the flow under its steps, the labels of the outputs of a branch, and the dot a run sends along each edge it takes.
#[component]
pub fn EdgeLayer(
    #[prop(into)] layout: Signal<FlowLayout>,
    #[prop(into)] run: Signal<Run>,
    /// The text on the edge of each output of a branch, by the id of that edge.
    #[prop(into)]
    labels: Signal<BTreeMap<String, String>>,
    /// The step that was just added: the edges that touch it draw themselves.
    #[prop(into)]
    arrived_id: Signal<Option<String>>,
    /// True once the flow was edited. Before that, edges are simply there: nothing plays when the page loads.
    #[prop(into)]
    has_edits: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let width = move || layout.with(|layout| layout.width);
    let height = move || layout.with(|layout| layout.height);
    let edges = move || layout.with(|layout| layout.edges.clone());
    let edge_path = move |edge: FlowEdge| {
        let toned = edge.clone();
        let tone = Signal::derive(move || run.with(|run| tone_of(run, &toned)));
        let touched = edge.clone();
        let is_new = Signal::derive(move || arrived_id.with(|id| touches(&touched, id.as_deref())));
        view! { <EdgePath edge=edge tone=tone is_new=is_new is_redrawn=has_edits /> }
    };
    let labelled_ids =
        move || labels.with(|labels| layout.with(|layout| labelled_ids_of(layout, labels)));
    let edge_label = move |id: String| {
        let id = StoredValue::new(id);
        let edge =
            Memo::new(move |_| layout.with(|layout| id.with_value(|id| edge_in(layout, id))));
        let label = Signal::derive(move || {
            let found = id.with_value(|id| labels.with(|labels| labels.get(id).cloned()));
            found.unwrap_or_default()
        });
        let at = Signal::derive(move || {
            let label_at = edge.with(|edge| edge.as_ref().and_then(|edge| edge.label_at));
            label_at.unwrap_or(Point { x: 0.0, y: 0.0 })
        });
        let tone = Signal::derive(move || {
            let found = edge.get();
            let Some(found) = found else {
                return EdgeTone::Idle;
            };
            run.with(|run| tone_of(run, &found))
        });
        view! { <EdgeLabel label=label at=at tone=tone /> }
    };
    let last_taken =
        Memo::new(move |_| run.with(|run| layout.with(|layout| last_taken_of(layout, run))));
    // Keyed on the run and the count of edges it took: each new edge sends one dot.
    let dots = move || {
        let is_still = should_reduce_motion.get();
        let edge = last_taken.get();
        let shows_dot = can_travel(edge.as_ref()) && !is_still;
        if !shows_dot {
            return Vec::new();
        }
        let Some(edge) = edge else {
            return Vec::new();
        };
        let key = run.with(dot_key_of);
        vec![(key, edge)]
    };
    let travel_dot = |(_, edge): ((u32, usize), FlowEdge)| view! { <TravelDot edge=edge /> };
    view! {
        <svg
            aria-hidden="true"
            width=width
            height=height
            class="pointer-events-none absolute top-0 left-0 overflow-visible"
        >
            <For each=edges key=|edge| format!("{} {}", edge.id, edge.path) children=edge_path />
        </svg>
        <For each=labelled_ids key=|id| id.clone() children=edge_label />
        <For each=dots key=|dot: &((u32, usize), FlowEdge)| dot.0 children=travel_dot />
    }
}
