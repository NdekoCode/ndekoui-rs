use dioxus::prelude::*;
use ndekoui_dioxus::icons::TriangleAlertIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{AlertRow, Fleet};
use super::parts::EmptyList;

#[component]
fn AlertItem(
    row: AlertRow,
    on_locate: EventHandler<u32>,
    on_acknowledge: EventHandler<u32>,
) -> Element {
    let id = row.id;
    let vehicle = row.vehicle;
    rsx! {
        li { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
            div { class: "flex gap-2.5",
                TriangleAlertIcon { class: "text-warning-foreground mt-0.5 size-4 shrink-0" }
                div { class: "flex min-w-0 flex-col leading-snug",
                    span { class: "text-[13px] font-medium", "{row.name}" }
                    span { class: "text-muted-foreground text-xs text-pretty", "{row.text}" }
                }
            }
            div { class: "flex items-center gap-2 ps-6.5",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_label: "Show {row.name}",
                    onclick: move |_| on_locate.call(vehicle),
                    "Show vehicle"
                }
                if row.is_read {
                    span { class: "text-muted-foreground text-xs", "Acknowledged" }
                } else {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_acknowledge.call(id),
                        "Acknowledge"
                    }
                }
            }
        }
    }
}

#[component]
pub fn Alerts(fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let rows = fleet.read().alert_rows();
    if rows.is_empty() {
        return rsx! {
            EmptyList {
                title: "No alert",
                line: "A blocked vehicle or a low battery shows up here.",
                action: "See the fleet",
                on_action: move |()| fleet.write().show_panel("fleet"),
            }
        };
    }
    rsx! {
        ul { class: "flex flex-col gap-1.5",
            for row in rows {
                AlertItem {
                    key: "{row.id}",
                    row,
                    on_locate: move |id: u32| fleet.write().selected = Some(id),
                    on_acknowledge: move |id: u32| fleet.write().acknowledge(id),
                }
            }
        }
    }
}
