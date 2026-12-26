use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MapPinIcon, PlusIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::sortable::Sortable;

const CARD: &str = "bg-card hairline-ring ring-border grid w-full min-w-0 max-w-3xl gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] md:grid-cols-[1fr_14rem]";

const MAP: &str = "bg-foreground/[0.03] h-56 w-full rounded-lg md:h-full";

const LONGEST_NAME: usize = 40;

#[derive(Clone, Debug, PartialEq)]
struct Stop {
    id: u32,
    name: String,
    x: f64,
    y: f64,
}

fn stop_of(id: u32, name: &str) -> Stop {
    let spread = f64::from(id * 53 % 160);
    let drop = f64::from(id * 37 % 140);
    Stop {
        id,
        name: name.to_string(),
        x: 20.0 + spread,
        y: 30.0 + drop,
    }
}

fn first_stops() -> Vec<Stop> {
    vec![
        stop_of(1, "Depot, Mill Road"),
        stop_of(5, "Flower market"),
        stop_of(3, "Hotel Aurel"),
        stop_of(4, "Saint Ivo church"),
    ]
}

fn next_id_of(stops: &[Stop]) -> u32 {
    let highest = stops.iter().map(|stop| stop.id).max();
    highest.unwrap_or_default() + 1
}

fn distance_between(first: &Stop, second: &Stop) -> f64 {
    let across = first.x - second.x;
    let down = first.y - second.y;
    across.hypot(down) / 10.0
}

fn distance_of(stops: &[Stop]) -> f64 {
    let legs = stops
        .windows(2)
        .map(|pair| distance_between(&pair[0], &pair[1]));
    legs.sum()
}

fn nearest_of(from: &Stop, stops: &[Stop]) -> usize {
    let mut nearest = 0;
    let mut shortest = f64::MAX;
    for (index, stop) in stops.iter().enumerate() {
        let distance = distance_between(from, stop);
        if distance < shortest {
            nearest = index;
            shortest = distance;
        }
    }
    nearest
}

fn shorter_order_of(stops: &[Stop]) -> Vec<Stop> {
    let mut left = stops.to_vec();
    if left.is_empty() {
        return left;
    }
    let mut order = vec![left.remove(0)];
    while !left.is_empty() {
        let from = &order[order.len() - 1];
        let next = nearest_of(from, &left);
        order.push(left.remove(next));
    }
    order
}

fn path_of(stops: &[Stop]) -> String {
    let points = stops.iter().map(|stop| format!("{},{}", stop.x, stop.y));
    let points: Vec<String> = points.collect();
    points.join(" ")
}

fn summary_of(stops: &[Stop]) -> String {
    let count = count_of(stops.len(), "stop", None);
    let distance = distance_of(stops);
    format!("{count}, {distance:.1} km")
}

#[component]
pub fn Sortable04() -> Element {
    let mut stops = use_signal(first_stops);
    let mut draft = use_signal(String::new);
    let is_blank = draft.read().trim().is_empty();
    let add = move |event: FormEvent| {
        event.prevent_default();
        let name = draft.read().trim().to_string();
        if name.is_empty() {
            return;
        }
        let id = next_id_of(&stops.read());
        stops.write().push(stop_of(id, &name));
        draft.set(String::new());
    };
    let shorten = move |_: MouseEvent| {
        let next = shorter_order_of(&stops.read());
        stops.set(next);
    };
    let is_shortest = shorter_order_of(&stops.read()) == *stops.read();
    let summary = summary_of(&stops.read());
    let is_last = stops.read().len() == 1;
    rsx! {
        section { aria_label: "Delivery round", class: CARD,
            div { class: "flex min-w-0 flex-col gap-3",
                div { class: "flex items-start justify-between gap-3",
                    div {
                        h3 { class: "text-sm font-medium", "Saturday round" }
                        p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{summary}" }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: is_shortest,
                        onclick: shorten,
                        "Shorten the round"
                    }
                }
                Sortable {
                    items: stops(),
                    aria_label: "Stops, in order",
                    has_handle: true,
                    class: "gap-1.5",
                    item_class: "bg-background shadow-none",
                    on_reorder: move |next: Vec<Stop>| stops.set(next),
                    get_key: move |stop: Stop| stop.id.to_string(),
                    get_label: move |stop: Stop| stop.name,
                    render_item: move |stop: Stop| rsx! {
                        div { class: "flex h-10 min-w-0 flex-1 items-center gap-2 pe-1.5",
                            MapPinIcon { class: "text-muted-foreground size-4 shrink-0" }
                            span { class: "min-w-0 flex-1 truncate text-[13px]", "{stop.name}" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                disabled: is_last,
                                aria_label: "Remove {stop.name}",
                                onclick: move |_| stops.write().retain(|listed| listed.id != stop.id),
                                XIcon {}
                            }
                        }
                    },
                }
                form { class: "flex gap-2", onsubmit: add,
                    Input {
                        class: "flex-1",
                        aria_label: "New stop",
                        placeholder: "Add a stop",
                        maxlength: "{LONGEST_NAME}",
                        value: draft(),
                        on_value_change: move |next: String| draft.set(next),
                    }
                    Button { r#type: "submit", variant: ButtonVariant::Outline, disabled: is_blank,
                        PlusIcon {}
                        "Add"
                    }
                }
            }
            svg {
                "viewBox": "0 0 200 200",
                role: "img",
                "aria-label": "Path of the round, {summary}",
                class: MAP,
                polyline {
                    points: path_of(&stops.read()),
                    fill: "none",
                    stroke: "var(--primary)",
                    "stroke-width": "2",
                    "stroke-linejoin": "round",
                    "stroke-dasharray": "4 4",
                }
                for (index , stop) in stops.cloned().into_iter().enumerate() {
                    g { key: "{stop.id}",
                        circle {
                            cx: "{stop.x}",
                            cy: "{stop.y}",
                            r: "9",
                            fill: "var(--card)",
                            stroke: "var(--primary)",
                            "stroke-width": "1.5",
                        }
                        text {
                            x: "{stop.x}",
                            y: "{stop.y + 3.0}",
                            "text-anchor": "middle",
                            "font-size": "9",
                            fill: "var(--foreground)",
                            "{index + 1}"
                        }
                    }
                }
            }
        }
    }
}
