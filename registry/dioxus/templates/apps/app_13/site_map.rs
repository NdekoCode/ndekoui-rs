use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::data::{PLACES, Place, ROADS};
use super::model::{Fleet, Mark, Status};

const MARK: &str =
    "cursor-pointer transition-transform duration-500 ease-linear motion-reduce:transition-none";

const NAME: &str = "fill-muted-foreground text-[4.8px] font-medium @5xl:text-[4.2px]";

fn mark_look_of(status: Status) -> &'static str {
    match status {
        Status::Working => "text-primary-ink",
        Status::Idle => "text-foreground",
        Status::Returning | Status::Charging => "text-muted-foreground",
        Status::Held => "text-warning-foreground",
        Status::Blocked => "text-destructive-ink",
    }
}

fn mark_style_of(mark: &Mark) -> String {
    format!(
        "transform:translate({:.2}px,{:.2}px)",
        mark.place.x, mark.place.y
    )
}

#[component]
fn Building(place: Place) -> Element {
    let middle_x = place.corner.x + place.width / 2.0;
    let middle_y = place.corner.y + place.height / 2.0;
    rsx! {
        g {
            rect {
                "x": "{place.corner.x}",
                "y": "{place.corner.y}",
                "width": "{place.width}",
                "height": "{place.height}",
                "rx": "2",
                class: "fill-card stroke-border",
                "stroke-width": "0.4",
            }
            text {
                "x": "{middle_x}",
                "y": "{middle_y}",
                "text-anchor": "middle",
                "dominant-baseline": "central",
                "font-size": "4.2",
                class: NAME,
                "{place.name}"
            }
        }
    }
}

#[component]
fn VehicleMark(mark: Mark, on_select: EventHandler<u32>) -> Element {
    let id = mark.id;
    rsx! {
        g {
            onclick: move |_| on_select.call(id),
            style: mark_style_of(&mark),
            class: cn(&[MARK, mark_look_of(mark.status)]),
            if mark.is_selected {
                circle { "r": "6.4", class: "fill-current opacity-20" }
            }
            circle { "r": "4", class: "fill-card stroke-current", "stroke-width": "1.2" }
            text {
                "text-anchor": "middle",
                "dominant-baseline": "central",
                "font-size": "4",
                class: "fill-foreground font-semibold tabular-nums",
                "{id}"
            }
        }
    }
}

#[component]
pub fn SiteMap(fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let marks = fleet.read().marks();
    let line = fleet.read().selected_line();
    rsx! {
        svg {
            "viewBox": "0 0 160 100",
            "preserveAspectRatio": "xMidYMid meet",
            "role": "img",
            "aria-label": "Site map with every vehicle, the list holds the same information",
            class: "size-full select-none",
            path {
                "d": ROADS,
                "fill": "none",
                "stroke-width": "7",
                "stroke-linecap": "round",
                class: "stroke-foreground/[0.08]",
            }
            for place in PLACES.iter() {
                Building { key: "{place.name}", place: *place }
            }
            path {
                "d": line,
                "fill": "none",
                "stroke-width": "1.2",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: "stroke-primary",
            }
            for mark in marks {
                VehicleMark {
                    key: "{mark.id}",
                    mark,
                    on_select: move |id: u32| fleet.write().selected = Some(id),
                }
            }
        }
    }
}
