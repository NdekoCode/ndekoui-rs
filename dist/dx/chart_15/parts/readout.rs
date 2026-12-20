#![allow(dead_code, reason = "each chart uses only some of the readout pieces")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::format::js_number;

const GLIDE: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

/// A mark on the crosshair travels with the reading, and appears in place when the reading opens.
const MARK_GLIDE: &str = "group-data-gliding/readout:transition-transform group-data-gliding/readout:duration-200 group-data-gliding/readout:ease-(--ease-out-strong)";

const BUBBLE: &str = "surface-raised flex max-w-[min(14rem,100cqw)] origin-bottom flex-col gap-1 rounded-lg px-2.5 py-1.5 text-xs";

const BUBBLE_FADE: &str = "transition-[opacity,scale] duration-[125ms] ease-(--ease-out-strong)";

const CROSSHAIR: &str = "bg-foreground/15 absolute inset-y-0 left-0 w-px -translate-x-1/2 transition-opacity duration-150";

fn glide_of(is_gliding: bool) -> &'static str {
    if is_gliding {
        return GLIDE;
    }
    ""
}

fn faded_unless(is_visible: bool) -> &'static str {
    if is_visible {
        return "";
    }
    "opacity-0"
}

fn hidden_bubble_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "";
    }
    "scale-[0.97] opacity-0"
}

fn gliding_attribute_of(is_gliding: bool) -> Option<&'static str> {
    if is_gliding {
        return Some("true");
    }
    None
}

/// The one readout of a plot: a crosshair, the marks on it and a bubble. Every position is a share
/// of the plot's width, so nothing is measured. The bubble slides from its left edge to its right
/// edge as it crosses the plot, and stays mounted to fade out where it was.
#[component]
pub fn Readout(
    /// From 0 at the left edge of the plot to 1 at its right edge.
    ratio: f64,
    /// Pixels from the top of the plot down to the point the bubble sits on.
    top: f64,
    is_visible: bool,
    /// True while the reading moves to another position: the bubble travels.
    is_gliding: bool,
    #[props(default = true)] has_crosshair: bool,
    /// What is drawn on the crosshair itself, such as the dot of each series.
    marks: Option<Element>,
    children: Element,
) -> Element {
    let glide = glide_of(is_gliding);
    let faded = faded_unless(is_visible);
    let share = js_number(ratio * 100.0);
    let row_top = js_number(top);
    let column_classes = cn(&["absolute inset-y-0 left-0 w-0", glide]);
    let crosshair_classes = cn(&[CROSSHAIR, faded]);
    let marks_classes = cn(&[
        "absolute inset-y-0 left-0 w-0 transition-opacity duration-150",
        faded,
    ]);
    let row_classes = cn(&["absolute top-0 left-0 size-0", glide]);
    let slide_classes = cn(&["absolute bottom-2.5 left-0 w-max", glide]);
    let bubble_classes = cn(&[BUBBLE, BUBBLE_FADE, hidden_bubble_of(is_visible)]);
    rsx! {
        div {
            "aria-hidden": "true",
            "data-gliding": gliding_attribute_of(is_gliding),
            class: "group/readout pointer-events-none absolute inset-0 z-10",
            div {
                class: "{column_classes}",
                style: "transform:translateX({share}cqw)",
                if has_crosshair {
                    span { class: "{crosshair_classes}" }
                }
                div { class: "{marks_classes}", {marks} }
                div {
                    class: "{row_classes}",
                    style: "transform:translateY({row_top}px)",
                    div {
                        class: "{slide_classes}",
                        style: "transform:translateX(-{share}%)",
                        div { class: "{bubble_classes}", {children} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ReadoutTitle(children: Element) -> Element {
    rsx! {
        span { class: "text-muted-foreground", {children} }
    }
}

/// One figure of the readout, with the colour of its series drawn as a short stroke. Text never
/// wears it.
#[component]
pub fn ReadoutRow(
    #[props(into)] value: String,
    #[props(into)] name: String,
    #[props(into)] color: Option<String>,
) -> Element {
    rsx! {
        span { class: "flex items-center gap-2",
            if let Some(color) = color {
                span {
                    class: "h-0.5 w-2.5 shrink-0 rounded-full",
                    style: "background-color:{color}",
                }
            }
            span { class: "text-[13px] font-medium tabular-nums", "{value}" }
            span { class: "text-muted-foreground min-w-0 truncate", "{name}" }
        }
    }
}

/// The mark of one series where the crosshair meets it, ringed in the colour of the surface.
#[component]
pub fn ReadoutDot(top: f64, #[props(into)] color: String) -> Element {
    let classes = cn(&[
        "ring-card absolute -top-1 left-0 size-2 rounded-full ring-2",
        MARK_GLIDE,
    ]);
    let offset = js_number(top);
    rsx! {
        span {
            class: "{classes}",
            style: "background-color:{color};transform:translate(-50%, {offset}px)",
        }
    }
}
