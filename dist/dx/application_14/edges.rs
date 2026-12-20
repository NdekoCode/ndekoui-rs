use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::layout::{FlowEdge, FlowLayout, Point, length_of};
use super::run::{Run, StepStatus, TRAVEL_MS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

const LABEL: &str = "hairline-ring absolute top-0 left-0 flex h-[18px] max-w-44 -translate-x-1/2 -translate-y-1/2 items-center rounded-md px-1.5 text-[11px] font-medium whitespace-nowrap transition-[color,background-color,opacity] duration-300";

const DOT: &str =
    "bg-primary pointer-events-none absolute top-0 left-0 -mt-1 -ml-1 size-2 rounded-full";

/// Plays the dot along the corners of its edge at one speed, fading in and out, as motion's
/// keyframes with `times` do. It runs once and leaves nothing behind.
const TRAVEL_SCRIPT: &str = r#"
const [mark, xs, ys, times, duration] = await dioxus.recv();
requestAnimationFrame(() => {
  const dot = document.querySelector(`[data-travel-dot="${mark}"]`);
  if (!dot) {
    return;
  }
  const moves = xs.map((x, index) => ({
    transform: `translate(${x}px, ${ys[index]}px)`,
    offset: times[index],
  }));
  dot.animate(moves, { duration, easing: "linear", fill: "forwards" });
  const fade = [
    { opacity: 0, offset: 0, easing: "ease-in-out" },
    { opacity: 1, offset: 0.12, easing: "ease-in-out" },
    { opacity: 1, offset: 0.85, easing: "ease-in-out" },
    { opacity: 0, offset: 1 },
  ];
  dot.animate(fade, { duration, fill: "forwards" });
});
"#;

fn is_stopped(status: Option<StepStatus>) -> bool {
    let was_skipped = status == Some(StepStatus::Skipped);
    let was_denied = status == Some(StepStatus::Denied);
    was_skipped || was_denied
}

/// An edge is left out when the run never came to it: its step was skipped, or its branch took another output.
fn is_left_out(run: &Run, edge: &FlowEdge) -> bool {
    let from_status = run.steps.get(&edge.from_id).map(|step_run| step_run.status);
    if is_stopped(from_status) {
        return true;
    }
    let Some(choice) = run.choices.get(&edge.from_id) else {
        return false;
    };
    let Some(output_id) = edge.output_id.as_ref() else {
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
fn EdgePath(path: String, tone: EdgeTone, is_new: bool, is_redrawn: bool) -> Element {
    let is_taken = tone == EdgeTone::Taken;
    let mut is_fill_inherited = use_hook(|| CopyValue::new(is_taken));
    let has_lost_fill = is_fill_inherited.cloned() && !is_taken;
    if has_lost_fill {
        is_fill_inherited.set(false);
    }
    let group_class = cn(&["transition-opacity duration-300", tone_class_of(tone)]);
    let entrance = entrance_of(is_new, is_redrawn);
    let line_class = cn(&["stroke-foreground/25", &entrance]);
    let fill_class = cn(&[
        "stroke-primary",
        fill_entrance_of(is_fill_inherited.cloned()),
    ]);
    let fill_style = format!("transition-duration:{TRAVEL_MS}ms");
    rsx! {
        g { class: group_class, "fill": "none",
            path {
                "d": "{path}",
                "pathLength": "1",
                "stroke-width": "1.5",
                class: line_class,
            }
            if is_taken {
                path {
                    "d": "{path}",
                    "pathLength": "1",
                    "stroke-width": "2",
                    style: "{fill_style}",
                    class: fill_class,
                }
            }
        }
    }
}

/// An output whose name was erased still has to read as an output.
fn shown_label_of(label: &str) -> &str {
    if label.trim().is_empty() {
        return "Unnamed";
    }
    label
}

/// The label hangs from a point without size, so centring it never widens the plane.
#[component]
fn EdgeLabel(label: String, at: Point, tone: EdgeTone) -> Element {
    let anchor_style = format!("translate:{}px {}px", at.x, at.y);
    let class = cn(&[LABEL, label_tone_of(tone)]);
    let shown = shown_label_of(&label);
    rsx! {
        span {
            class: "absolute top-0 left-0 size-0 transition-[translate] duration-300 ease-(--ease-out-strong)",
            style: "{anchor_style}",
            span { class,
                span { class: "truncate", "{shown}" }
            }
        }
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

/// One dot goes along the edge the run just took, once. It moves with a transform and leaves no loop
/// behind. It keeps the route of that moment: an edit that moves the edge later does not send it again.
#[component]
fn TravelDot(mark: String, edge: FlowEdge) -> Element {
    let route = use_hook(|| edge.points.clone());
    let first = route[0];
    let start_style = format!(
        "transform:translate({}px, {}px);opacity:0",
        first.x, first.y
    );
    let dot_mark = mark.clone();
    let play = move |_: MountedEvent| {
        let xs: Vec<f64> = route.iter().map(|point| point.x).collect();
        let ys: Vec<f64> = route.iter().map(|point| point.y).collect();
        let times = shares_of(&route);
        let script = document::eval(TRAVEL_SCRIPT);
        let _ = script.send((mark.clone(), xs, ys, times, TRAVEL_MS));
    };
    rsx! {
        span {
            "aria-hidden": "true",
            "data-travel-dot": "{dot_mark}",
            style: "{start_style}",
            onmounted: play,
            class: DOT,
        }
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

/// The edge the dot goes along, unless the edge has no length or motion is reduced.
fn dot_edge_of(last_taken: Option<&FlowEdge>, should_reduce_motion: bool) -> Option<FlowEdge> {
    if should_reduce_motion {
        return None;
    }
    let edge = last_taken?;
    let can_travel = length_of(&edge.points) > 0.0;
    if !can_travel {
        return None;
    }
    Some(edge.clone())
}

/// The edges of the flow, the labels of the outputs of each branch, and the dot of the run.
/// `labels` holds the text on the edge of each output of a branch, by the id of that edge.
/// `arrived_id` is the step that was just added: the edges that touch it draw themselves.
/// `has_edits` is true once the flow was edited. Before that, edges are simply there: nothing plays
/// when the page loads.
#[component]
pub fn EdgeLayer(
    layout: FlowLayout,
    run: Run,
    labels: BTreeMap<String, String>,
    #[props(!optional)] arrived_id: Option<String>,
    has_edits: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let last_taken_id = run.taken.last();
    let last_taken = layout
        .edges
        .iter()
        .find(|edge| Some(&edge.id) == last_taken_id);
    let dot_edge = dot_edge_of(last_taken, should_reduce_motion());
    let dot_mark = format!("{} {}", run.token, run.taken.len());
    let arrived = arrived_id.as_deref();
    let paths = layout.edges.iter().map(|edge| {
        let tone = tone_of(&run, edge);
        let is_new = touches(edge, arrived);
        rsx! {
            EdgePath {
                key: "{edge.id} {edge.path}",
                path: edge.path.clone(),
                tone,
                is_new,
                is_redrawn: has_edits,
            }
        }
    });
    let edge_labels = layout.edges.iter().filter_map(|edge| {
        let label = labels.get(&edge.id)?;
        let at = edge.label_at?;
        let tone = tone_of(&run, edge);
        let shown = rsx! {
            EdgeLabel {
                key: "{edge.id}",
                label: label.clone(),
                at,
                tone,
            }
        };
        Some(shown)
    });
    rsx! {
        svg {
            "aria-hidden": "true",
            width: "{layout.width}",
            height: "{layout.height}",
            class: "pointer-events-none absolute top-0 left-0 overflow-visible",
            {paths}
        }
        {edge_labels}
        if let Some(edge) = dot_edge {
            TravelDot { key: "{dot_mark}", mark: dot_mark.clone(), edge }
        }
    }
}
