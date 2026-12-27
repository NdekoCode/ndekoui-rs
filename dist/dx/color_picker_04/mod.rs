use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowLeftRightIcon, Trash2Icon};
use ndekoui_dioxus::motion::use_measured_size;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::color_picker::{Color, ColorPicker};
use crate::components::copy_button::CopyButton;
use crate::components::segments::{Segment, Segments};
use crate::components::slider::Slider;

use self::parts::surface::CARD;

const MOST_STOPS: usize = 6;

const FEWEST_STOPS: usize = 2;

const TRACK: &str =
    "hairline-ring ring-foreground/15 relative h-7 cursor-copy touch-none rounded-md";

const HANDLE: &str = "absolute top-1/2 size-5 -translate-x-1/2 -translate-y-1/2 cursor-grab touch-none rounded-full border-2 border-white shadow-[0_0_0_1px_rgb(0_0_0/0.3),0_1px_3px_rgb(0_0_0/0.3)] outline-none transition-[scale] duration-150 active:scale-110 active:cursor-grabbing focus-visible:ring-[3px] focus-visible:ring-ring/60 data-active:scale-125 motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    id: u32,
    at: f64,
    color: Color,
}

fn stop_of(id: u32, at: f64, color: Color) -> Stop {
    Stop { id, at, color }
}

fn first_stops() -> Vec<Stop> {
    vec![
        stop_of(1, 0.0, Color::from_rgb(12, 74, 110)),
        stop_of(2, 55.0, Color::from_rgb(217, 119, 6)),
        stop_of(3, 100.0, Color::from_rgb(254, 215, 170)),
    ]
}

fn ordered(stops: &[Stop]) -> Vec<Stop> {
    let mut stops = stops.to_vec();
    stops.sort_by(|first, second| first.at.total_cmp(&second.at));
    stops
}

fn stop_list_of(stops: &[Stop]) -> String {
    let stops = ordered(stops);
    let texts: Vec<String> = stops
        .iter()
        .map(|stop| {
            let css = stop.color.css();
            let at = stop.at.round();
            format!("{css} {at}%")
        })
        .collect();
    texts.join(", ")
}

fn gradient_of(kind: &str, angle: f64, stops: &[Stop]) -> String {
    let list = stop_list_of(stops);
    if kind == "radial" {
        return format!("radial-gradient(circle at center, {list})");
    }
    let angle = angle.round();
    format!("linear-gradient({angle}deg, {list})")
}

fn mixed(first: Color, second: Color, share: f64) -> Color {
    let from = first.rgb();
    let to = second.rgb();
    let channel = |index: usize| {
        let start = f64::from(from[index]);
        let end = f64::from(to[index]);
        (start + (end - start) * share).round() as u8
    };
    Color::from_rgb(channel(0), channel(1), channel(2))
}

fn color_at(stops: &[Stop], at: f64) -> Color {
    let stops = ordered(stops);
    let before = stops.iter().rev().find(|stop| stop.at <= at);
    let after = stops.iter().find(|stop| stop.at >= at);
    match (before, after) {
        (Some(before), Some(after)) => {
            let gap = (after.at - before.at).max(0.01);
            mixed(before.color, after.color, (at - before.at) / gap)
        }
        (Some(only), None) | (None, Some(only)) => only.color,
        (None, None) => Color::from_rgb(0, 0, 0),
    }
}

fn move_stop(stops: &mut [Stop], id: u32, at: f64) {
    let found = stops.iter_mut().find(|stop| stop.id == id);
    if let Some(stop) = found {
        stop.at = at.clamp(0.0, 100.0);
    }
}

fn paint_stop(stops: &mut [Stop], id: u32, color: Color) {
    let found = stops.iter_mut().find(|stop| stop.id == id);
    if let Some(stop) = found {
        stop.color = color;
    }
}

fn reverse(stops: &mut [Stop]) {
    for stop in stops {
        stop.at = 100.0 - stop.at;
    }
}

fn add_stop(stops: &mut Vec<Stop>, at: f64) -> Option<u32> {
    if stops.len() >= MOST_STOPS {
        return None;
    }
    let highest = stops.iter().map(|stop| stop.id).max();
    let id = highest.unwrap_or(0) + 1;
    let color = color_at(stops, at);
    stops.push(stop_of(id, at, color));
    Some(id)
}

fn remove_stop(stops: &mut Vec<Stop>, id: u32) -> Option<u32> {
    if stops.len() <= FEWEST_STOPS {
        return None;
    }
    stops.retain(|stop| stop.id != id);
    ordered(stops).first().map(|stop| stop.id)
}

fn step_of(key: &str) -> Option<f64> {
    match key {
        "ArrowLeft" | "ArrowDown" => Some(-1.0),
        "ArrowRight" | "ArrowUp" => Some(1.0),
        "PageDown" => Some(-10.0),
        "PageUp" => Some(10.0),
        _ => None,
    }
}

fn handle_style_of(stop: Stop) -> String {
    let at = stop.at;
    let color = stop.color.css();
    format!("left:{at:.2}%;background:{color}")
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new("linear", "Linear"),
        Segment::new("radial", "Radial"),
    ]
}

const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
try {
  point?.closest("[data-stop-handle]")?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let with_x = CAPTURE.replace("__X__", &point.x.to_string());
    let with_y = with_x.replace("__Y__", &point.y.to_string());
    let script = with_y.replace("__POINTER__", &event.pointer_id().to_string());
    let _ = document::eval(&script);
}

#[component]
pub fn ColorPicker04() -> Element {
    let track = use_measured_size();
    let mut stops = use_signal(first_stops);
    let mut active = use_signal(|| 2_u32);
    let mut kind = use_signal(|| "linear".to_string());
    let mut angle = use_signal(|| 120.0_f64);
    let mut drag = use_signal(|| None::<(f64, f64)>);
    let gradient = gradient_of(&kind.read(), angle(), &stops.read());
    let bar = gradient_of("linear", 90.0, &stops.read());
    let current = stops
        .read()
        .iter()
        .find(|stop| stop.id == active())
        .copied();
    let count = stops.read().len();
    let track_width = move || track.size().map_or(1.0, |size| size.width.max(1.0));
    let mut remove = move || {
        let next = remove_stop(&mut stops.write(), *active.peek());
        if let Some(next) = next {
            active.set(next);
        }
    };
    let add = move |event: PointerEvent| {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        let at = event.element_coordinates().x / track_width() * 100.0;
        let added = add_stop(&mut stops.write(), at.clamp(0.0, 100.0));
        if let Some(id) = added {
            active.set(id);
        }
    };
    let mut grab = move |event: PointerEvent, stop: Stop| {
        event.stop_propagation();
        capture_pointer(&event);
        active.set(stop.id);
        drag.set(Some((event.client_coordinates().x, stop.at)));
    };
    let mut follow = move |event: PointerEvent, id: u32| {
        let Some((pointer, at)) = drag() else {
            return;
        };
        let moved = (event.client_coordinates().x - pointer) / track_width() * 100.0;
        move_stop(&mut stops.write(), id, at + moved);
    };
    let mut press_key = move |event: KeyboardEvent, stop: Stop| {
        let key = event.key().to_string();
        let is_removal = key == "Delete" || key == "Backspace";
        if is_removal {
            event.prevent_default();
            remove();
            return;
        }
        if let Some(step) = step_of(&key) {
            event.prevent_default();
            move_stop(&mut stops.write(), stop.id, stop.at + step);
        }
    };
    rsx! {
        section { aria_label: "Gradient builder", class: cn(&[CARD, "grid w-full max-w-2xl gap-5 p-4 sm:grid-cols-[1fr_15rem]"]),
            div { class: "flex min-w-0 flex-col gap-4",
                div { class: "hairline-ring ring-foreground/10 min-h-40 flex-1 rounded-lg", style: "background:{gradient}" }
                div { class: "px-2.5",
                    div {
                        class: TRACK,
                        style: "background:{bar}",
                        onresize: move |event| track.measure(event),
                        onpointerdown: add,
                        for stop in stops() {
                            div {
                                key: "{stop.id}",
                                "data-stop-handle": "true",
                                role: "slider",
                                tabindex: "0",
                                aria_label: "Stop {stop.color.hex()}",
                                aria_valuemin: "0",
                                aria_valuemax: "100",
                                aria_valuenow: "{stop.at.round()}",
                                class: HANDLE,
                                style: handle_style_of(stop),
                                "data-active": (active() == stop.id).then_some("true"),
                                onfocus: move |_| active.set(stop.id),
                                onpointerdown: move |event| grab(event, stop),
                                onpointermove: move |event| follow(event, stop.id),
                                onpointerup: move |_| drag.set(None),
                                onpointercancel: move |_| drag.set(None),
                                onkeydown: move |event| press_key(event, stop),
                            }
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs", "Press the bar to add a stop, drag or use the arrow keys to move it." }
                div { class: "flex flex-wrap items-center gap-2",
                    Segments {
                        label: "Kind of gradient",
                        value: kind(),
                        segments: kind_segments(),
                        on_value_change: move |next| kind.set(next),
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| reverse(&mut stops.write()),
                        ArrowLeftRightIcon {}
                        "Reverse"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: count <= FEWEST_STOPS,
                        onclick: move |_| remove(),
                        Trash2Icon {}
                        "Remove stop"
                    }
                }
                if kind() == "linear" {
                    div { class: "flex items-center gap-3 text-xs",
                        span { class: "text-muted-foreground", "Angle" }
                        Slider {
                            class: "flex-1",
                            value: vec![angle()],
                            max: 360.0,
                            large_step: 15.0,
                            thumb_labels: vec!["Angle".to_string()],
                            on_value_change: move |values: Vec<f64>| angle.set(values.first().copied().unwrap_or_default()),
                        }
                        span { class: "w-14 text-right tabular-nums", "{angle().round()} deg" }
                    }
                }
            }
            div { class: "flex min-w-0 flex-col gap-4",
                if let Some(stop) = current {
                    ColorPicker {
                        value: stop.color,
                        on_value_change: move |next| paint_stop(&mut stops.write(), active(), next),
                    }
                }
                div { class: "bg-foreground/[0.03] mt-auto flex items-start gap-2 rounded-md p-2",
                    code { class: "line-clamp-3 min-w-0 flex-1 font-mono text-xs break-words", "{gradient}" }
                    CopyButton { text: gradient.clone(), label: "Copy the gradient" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
