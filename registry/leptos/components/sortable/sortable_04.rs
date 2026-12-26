use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MapPinIcon, PlusIcon, XIcon};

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

fn name_of(stops: &[Stop], id: u32) -> String {
    let found = stops.iter().find(|stop| stop.id == id);
    found.map(|stop| stop.name.clone()).unwrap_or_default()
}

#[component]
pub fn Sortable04() -> impl IntoView {
    let stops = RwSignal::new(first_stops());
    let draft = RwSignal::new(String::new());
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let name = draft.with_untracked(|draft| draft.trim().to_string());
        if name.is_empty() {
            return;
        }
        let id = stops.with_untracked(|stops| next_id_of(stops));
        stops.update(|stops| stops.push(stop_of(id, &name)));
        draft.set(String::new());
    };
    let shorten = move |_: ev::MouseEvent| stops.update(|stops| *stops = shorter_order_of(stops));
    let is_shortest = Signal::derive(move || stops.with(|stops| shorter_order_of(stops) == *stops));
    let summary = move || stops.with(|stops| summary_of(stops));
    let is_last = Signal::derive(move || stops.with(Vec::len) == 1);
    let path = move || stops.with(|stops| path_of(stops));
    let render_item = move |stop: Stop| {
        let id = stop.id;
        let name = move || stops.with(|stops| name_of(stops, id));
        view! {
            <div class="flex h-10 min-w-0 flex-1 items-center gap-2 pe-1.5">
                <MapPinIcon class="text-muted-foreground size-4 shrink-0" />
                <span class="min-w-0 flex-1 truncate text-[13px]">{name}</span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=is_last
                    attr:aria-label=format!("Remove {}", stop.name)
                    on_click=move |_: ev::MouseEvent| {
                        stops.update(|stops| stops.retain(|listed| listed.id != id))
                    }
                >
                    <XIcon />
                </Button>
            </div>
        }
        .into_any()
    };
    let pins = move || {
        let drawn = stops.get().into_iter().enumerate().map(|(index, stop)| {
            view! {
                <g>
                    <circle
                        cx=stop.x
                        cy=stop.y
                        r="9"
                        fill="var(--card)"
                        stroke="var(--primary)"
                        stroke-width="1.5"
                    ></circle>
                    <text
                        x=stop.x
                        y=stop.y + 3.0
                        text-anchor="middle"
                        font-size="9"
                        fill="var(--foreground)"
                    >
                        {index + 1}
                    </text>
                </g>
            }
        });
        drawn.collect_view()
    };
    view! {
        <section aria-label="Delivery round" class=CARD>
            <div class="flex min-w-0 flex-col gap-3">
                <div class="flex items-start justify-between gap-3">
                    <div>
                        <h3 class="text-sm font-medium">"Saturday round"</h3>
                        <p
                            aria-live="polite"
                            class="text-muted-foreground text-xs tabular-nums"
                        >
                            {summary}
                        </p>
                    </div>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=is_shortest
                        on_click=shorten
                    >
                        "Shorten the round"
                    </Button>
                </div>
                <Sortable
                    items=stops
                    aria_label="Stops, in order"
                    has_handle=true
                    class="gap-1.5"
                    item_class="bg-background shadow-none"
                    on_reorder={move |next: Vec<Stop>| stops.set(next)}
                    get_key=move |stop: Stop| stop.id.to_string()
                    get_label=move |stop: Stop| stop.name
                    render_item=render_item
                />
                <form class="flex gap-2" on:submit=add>
                    <Input
                        class="flex-1"
                        value=draft
                        on_value_change=move |next: String| draft.set(next)
                        attr:aria-label="New stop"
                        attr:placeholder="Add a stop"
                        attr:maxlength=LONGEST_NAME.to_string()
                    />
                    <Button
                        r#type="submit"
                        variant=ButtonVariant::Outline
                        disabled=is_blank
                    >
                        <PlusIcon />
                        "Add"
                    </Button>
                </form>
            </div>
            <svg
                viewBox="0 0 200 200"
                role="img"
                aria-label=move || format!("Path of the round, {}", summary())
                class=MAP
            >
                <polyline
                    points=path
                    fill="none"
                    stroke="var(--primary)"
                    stroke-width="2"
                    stroke-linejoin="round"
                    stroke-dasharray="4 4"
                ></polyline>
                {pins}
            </svg>
        </section>
    }
}
