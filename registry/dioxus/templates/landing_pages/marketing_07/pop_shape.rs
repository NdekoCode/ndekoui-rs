use dioxus::prelude::*;
use ndekoui_dioxus::motion::{EASE_IN_OUT, Transition};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    Circle,
    Ring,
    Square,
    Pill,
}

const POP: Transition = Transition::spring(0.5, 0.0);

/// Under reduced motion the shape only fades in.
const FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const SHAPE: &str = "pointer-events-none absolute opacity-90";

fn kind_class_of(kind: ShapeKind) -> &'static str {
    match kind {
        ShapeKind::Circle => "rounded-full",
        ShapeKind::Ring => "rounded-full border-[7px] bg-transparent",
        ShapeKind::Square => "rounded-2xl",
        ShapeKind::Pill => "rounded-full",
    }
}

/// A ring is drawn by its border, the other shapes by their fill.
fn paint_of(kind: ShapeKind, color: &str) -> String {
    if kind == ShapeKind::Ring {
        return format!("border-color:{color}");
    }
    format!("background-color:{color}")
}

fn hidden_look_of(fades: bool) -> &'static str {
    if fades {
        return "opacity:0";
    }
    "opacity:0;transform:scale(0.4)"
}

fn popped_look_of(delay: f64) -> String {
    let timing = POP.css_timing();
    let fade_in = timing.transition("opacity");
    let grow = timing.transition("transform");
    let delay_ms = delay * 1000.0;
    format!("opacity:1;transform:none;transition:{fade_in},{grow};transition-delay:{delay_ms}ms")
}

fn faded_look_of() -> String {
    let timing = FADE.css_timing();
    let fade_in = timing.transition("opacity");
    format!("opacity:1;transition:{fade_in}")
}

fn look_of(is_seen: bool, fades: bool, delay: f64) -> String {
    if !is_seen {
        let hidden = hidden_look_of(fades);
        return hidden.to_string();
    }
    if fades {
        return faded_look_of();
    }
    popped_look_of(delay)
}

/// A flat shape in a series colour that pops in, shrunk and faded, the
/// first time it comes on screen. Under reduced motion it only fades in.
#[component]
pub fn PopShape(
    kind: ShapeKind,
    series: SeriesSlot,
    class: &'static str,
    #[props(default)] delay: f64,
) -> Element {
    let mut is_seen = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let color = series_color_of(series);
    let paint = paint_of(kind, color);
    let classes = cn(&[SHAPE, kind_class_of(kind), class]);
    let look = look_of(is_seen(), should_reduce_motion(), delay);
    rsx! {
        span {
            "aria-hidden": "true",
            style: "{paint};{look}",
            class: classes,
            onvisible: move |event| {
                let is_on_screen = event.is_intersecting().unwrap_or_default();
                if is_on_screen {
                    is_seen.set(true);
                }
            },
        }
    }
}
