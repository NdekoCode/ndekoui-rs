use dioxus::prelude::*;

use ndekoui_dioxus::cn;

use super::data::{DATES, RUNS, rate_of};
use super::panel::HINT;

const WIDTH: f64 = 100.0;

const HEIGHT: f64 = 40.0;

const TARGET: f64 = 80.0;

const COLUMN: &str = "focus-visible:ring-ring/40 group relative h-full flex-1 cursor-pointer rounded-md outline-none transition-colors duration-150 focus-visible:ring-2";

fn x_of(run: usize) -> f64 {
    let step = WIDTH / RUNS as f64;
    step * (run as f64 + 0.5)
}

fn y_of(rate: f64) -> f64 {
    HEIGHT - rate / 100.0 * HEIGHT
}

fn path_of(topic: &str) -> String {
    let mut steps = Vec::new();
    for run in 0..RUNS {
        let command = match run {
            0 => "M",
            _ => "L",
        };
        let x = x_of(run);
        let y = y_of(rate_of(run, topic));
        steps.push(format!("{command}{x:.2} {y:.2}"));
    }
    steps.join(" ")
}

fn column_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[COLUMN, "bg-primary/10"]);
    }
    cn(&[COLUMN, "hover:bg-foreground/5"])
}

fn dot_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary ring-card absolute left-1/2 size-3 -translate-x-1/2 translate-y-1/2 rounded-full ring-2 transition-[bottom] duration-200 motion-reduce:transition-none";
    }
    "bg-primary ring-card absolute left-1/2 size-2 -translate-x-1/2 translate-y-1/2 rounded-full ring-2 transition-[bottom] duration-200 motion-reduce:transition-none"
}

fn dot_style_of(rate: f64) -> String {
    format!("bottom:{rate:.2}%")
}

pub fn percent(rate: f64) -> String {
    format!("{rate:.0}%")
}

fn label_of(run: usize, topic: &str) -> String {
    let number = run + 1;
    let rate = percent(rate_of(run, topic));
    format!("Run {number}, {}, {rate} passed", DATES[run])
}

#[component]
pub fn Trend(topic: String, open: usize, on_open: EventHandler<usize>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "relative h-44",
                svg {
                    "aria-hidden": "true",
                    class: "absolute inset-0 size-full overflow-visible",
                    "viewBox": "0 0 100 40",
                    "preserveAspectRatio": "none",
                    line {
                        x1: "0",
                        x2: "100",
                        y1: "{y_of(TARGET)}",
                        y2: "{y_of(TARGET)}",
                        "stroke": "currentColor",
                        "stroke-opacity": "0.25",
                        "vector-effect": "non-scaling-stroke",
                    }
                    path {
                        d: path_of(&topic),
                        "fill": "none",
                        "stroke": "var(--primary)",
                        "stroke-width": "2",
                        "stroke-linejoin": "round",
                        "vector-effect": "non-scaling-stroke",
                    }
                }
                div { role: "group", "aria-label": "Runs", class: "absolute inset-0 flex",
                    for run in 0..RUNS {
                        button {
                            key: "{run}",
                            r#type: "button",
                            aria_pressed: "{run == open}",
                            aria_label: label_of(run, &topic),
                            class: column_class_of(run == open),
                            onclick: move |_| on_open.call(run),
                            span { class: dot_class_of(run == open), style: dot_style_of(rate_of(run, &topic)) }
                        }
                    }
                }
            }
            div { "aria-hidden": "true", class: cn(&[HINT, "flex text-center"]),
                for date in DATES {
                    span { key: "{date}", class: "flex-1 px-1 text-pretty", "{date}" }
                }
            }
            p { class: HINT, "The line across is the goal, {percent(TARGET)}." }
        }
    }
}
