use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;

const VIEW: i32 = 120;

const CENTRE: i32 = VIEW / 2;

const RADIUS: i32 = 52;

const STROKE_WIDTH: i32 = 8;

const CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * RADIUS as f64;

fn open_length_of(score: i32, max: i32) -> f64 {
    let ratio = f64::from(score) / f64::from(max);
    let at_least_none = f64::from(0).max(ratio);
    let share = f64::from(1).min(at_least_none);
    let open = f64::from(1) - share;
    CIRCUMFERENCE * open
}

fn eased_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-[stroke-dashoffset] duration-[1100ms] ease-(--ease-out-strong)"
}

#[component]
pub fn ScoreRing(
    score: i32,
    max: i32,
    should_reduce_motion: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class = cn(&[
        "relative inline-flex size-32 shrink-0 items-center justify-center",
        &caller_classes,
    ]);
    let view_box = format!("0 0 {} {}", VIEW, VIEW);
    let stroke_dasharray = number_text(CIRCUMFERENCE);
    let stroke_dashoffset = number_text(open_length_of(score, max));
    let class_2 = cn(&["stroke-primary", eased_of(should_reduce_motion)]);
    rsx! {
        span { class,
            svg {
                "aria-hidden": "true",
                "viewBox": view_box,
                class: "absolute inset-0 size-full -rotate-90",
                circle {
                    "cx": "{CENTRE}",
                    "cy": "{CENTRE}",
                    "r": "{RADIUS}",
                    "fill": "none",
                    "stroke-width": "{STROKE_WIDTH}",
                    class: "stroke-foreground/10",
                }
                circle {
                    "cx": "{CENTRE}",
                    "cy": "{CENTRE}",
                    "r": "{RADIUS}",
                    "fill": "none",
                    "stroke-width": "{STROKE_WIDTH}",
                    "stroke-linecap": "round",
                    "stroke-dasharray": stroke_dasharray,
                    "stroke-dashoffset": stroke_dashoffset,
                    class: class_2,
                }
            }
            {children}
        }
    }
}
