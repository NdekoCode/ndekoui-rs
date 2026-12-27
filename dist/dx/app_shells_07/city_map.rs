use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::{PARKS, RIVER, STREETS};
use super::model::{City, Dock};

const MAP: &str = "bg-foreground/[0.03] focus-visible:ring-ring/25 absolute inset-0 touch-none overflow-hidden outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const WORLD: &str =
    "transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn world_look_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "transition-none";
    }
    ""
}

fn hand_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "cursor-grabbing";
    }
    "cursor-grab"
}

fn mark_look_of(dock: &Dock) -> &'static str {
    if dock.bikes == 0 {
        return "text-muted-foreground cursor-pointer";
    }
    "text-primary cursor-pointer"
}

fn mark_place_of(dock: &Dock) -> String {
    format!("transform:translate({}px,{}px)", dock.x, dock.y)
}

#[component]
fn DockMark(dock: Dock, city: Signal<City>) -> Element {
    let mut city = city;
    let is_selected = city.read().selected == Some(dock.id);
    rsx! {
        g {
            style: mark_place_of(&dock),
            class: mark_look_of(&dock),
            onpointerdown: move |event: PointerEvent| event.stop_propagation(),
            onclick: move |_| city.write().select(dock.id),
            if is_selected {
                circle { "r": "5.6", class: "fill-current opacity-20" }
            }
            circle { "r": "3.4", class: "fill-card stroke-current", "stroke-width": "1" }
            text {
                "text-anchor": "middle",
                "dominant-baseline": "central",
                "font-size": "3.4",
                class: "fill-foreground font-semibold tabular-nums",
                "{dock.bikes}"
            }
        }
    }
}

#[component]
pub fn CityMap(city: Signal<City>) -> Element {
    let mut city = city;
    let camera = city.read().camera;
    let is_dragging = city.read().is_dragging();
    let docks = city.read().shown();
    let grab = move |event: PointerEvent| {
        let place = event.client_coordinates();
        city.write().grab(place.x, place.y);
    };
    let drag = move |event: PointerEvent| {
        let is_dragging = city.peek().is_dragging();
        if !is_dragging {
            return;
        }
        let place = event.client_coordinates();
        city.write().drag(place.x, place.y);
    };
    let press = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let is_browser_zoom = modifiers.ctrl() || modifiers.meta();
        if is_browser_zoom {
            return;
        }
        let key = event.key().to_string();
        let is_used = city.write().press_key(&key);
        if is_used {
            event.prevent_default();
        }
    };
    rsx! {
        div {
            class: cn(&[MAP, hand_of(is_dragging)]),
            tabindex: "0",
            role: "application",
            aria_label: "City map. Arrow keys move it, plus and minus zoom, zero shows everything.",
            onpointerdown: grab,
            onpointermove: drag,
            onpointerup: move |_| city.write().release(),
            onpointerleave: move |_| city.write().release(),
            onkeydown: press,
            svg {
                "viewBox": "0 0 160 100",
                "preserveAspectRatio": "xMidYMid slice",
                "aria-hidden": "true",
                class: "size-full select-none",
                g { style: camera.style(), class: cn(&[WORLD, world_look_of(is_dragging)]),
                    for (x, y, width, height) in PARKS {
                        rect {
                            key: "{x}-{y}",
                            "x": "{x}",
                            "y": "{y}",
                            "width": "{width}",
                            "height": "{height}",
                            "rx": "3",
                            class: "fill-success/15",
                        }
                    }
                    path {
                        "d": RIVER,
                        "fill": "none",
                        "stroke-width": "7",
                        class: "stroke-info/20",
                    }
                    path {
                        "d": STREETS,
                        "fill": "none",
                        "stroke-width": "1.6",
                        class: "stroke-foreground/[0.08]",
                    }
                    for dock in docks {
                        DockMark { key: "{dock.id}", dock, city }
                    }
                }
            }
        }
    }
}
