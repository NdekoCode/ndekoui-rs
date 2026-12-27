use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::dom::focus_later;
use super::model::{FILTERS, Fleet, VehicleRow};
use super::parts::{BatteryMeter, EmptyList, SearchField, StatusBadge};

const OPEN_ROW: &str = "[aria-label='Vehicles'] [aria-pressed='true']";

const ROW: &str = "focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[1.75rem_minmax(0,1fr)_auto] items-center gap-x-2.5 rounded-lg p-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn row_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-primary/[0.08]";
    }
    "hover:bg-foreground/[0.04]"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

fn filter_segments() -> Vec<Segment> {
    let filters = FILTERS.into_iter();
    let segments = filters.map(|filter| Segment::new(filter.label(), filter.label()));
    segments.collect()
}

#[component]
fn VehicleButton(row: VehicleRow, on_select: EventHandler<u32>) -> Element {
    let id = row.id;
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{row.is_selected}",
            "data-vehicle": "{id}",
            onclick: move |_| on_select.call(id),
            class: cn(&[ROW, row_look_of(row.is_selected)]),
            span { class: "bg-foreground/[0.06] flex size-7 items-center justify-center rounded-full text-xs font-semibold tabular-nums",
                "{id}"
            }
            span { class: "flex min-w-0 flex-col leading-tight",
                span { class: "truncate text-[13px] font-medium", "{row.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{row.line}" }
            }
            span { class: "flex flex-col items-end gap-1",
                StatusBadge { status: row.status }
                BatteryMeter { battery: row.battery }
            }
        }
    }
}

#[component]
pub fn FleetList(fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let rows = fleet.read().vehicle_rows();
    let is_empty = rows.is_empty();
    let query = fleet.read().query.clone();
    let filter = fleet.read().filter.label();
    let walk = move |event: KeyboardEvent| {
        let step = step_of(&event.key().to_string());
        if step == 0 {
            return;
        }
        event.prevent_default();
        fleet.write().step_selected(step);
        focus_later(OPEN_ROW);
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            SearchField {
                label: "Search a vehicle",
                value: query,
                on_change: move |text: String| fleet.write().query = text,
            }
            Segments {
                label: "Status",
                value: filter,
                segments: filter_segments(),
                on_value_change: move |label: String| fleet.write().show_filter(&label),
                class: "w-full",
                item_class: "flex-1",
            }
            if is_empty {
                EmptyList {
                    title: "No vehicle here",
                    line: "Try another name, or look at the whole fleet again.",
                    action: "Show all vehicles",
                    on_action: move |()| fleet.write().clear_filters(),
                }
            }
            div { role: "group", "aria-label": "Vehicles", onkeydown: walk, class: "flex flex-col gap-px",
                for row in rows {
                    VehicleButton {
                        key: "{row.id}",
                        row,
                        on_select: move |id: u32| fleet.write().selected = Some(id),
                    }
                }
            }
        }
    }
}
