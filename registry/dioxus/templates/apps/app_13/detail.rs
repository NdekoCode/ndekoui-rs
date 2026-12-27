use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Fleet, VehicleView};
use super::parts::{BatteryMeter, StatusBadge};

#[component]
fn Fact(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex justify-between gap-3 text-[13px]",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "truncate font-medium tabular-nums", "{value}" }
        }
    }
}

#[component]
fn Offers(id: u32, fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let rows = fleet.read().waiting_rows();
    if rows.is_empty() {
        return rsx! {
            p { class: "text-muted-foreground text-xs", "No mission is waiting." }
        };
    }
    rsx! {
        section { class: "flex flex-col gap-1.5",
            h3 { class: "text-[13px] font-medium", "Give it a mission" }
            ul { class: "flex flex-col gap-1",
                for row in rows {
                    li { key: "{row.id}", class: "flex items-center gap-2",
                        span { class: "flex min-w-0 flex-1 flex-col leading-tight",
                            span { class: "truncate text-[13px]", "{row.cargo}" }
                            span { class: "text-muted-foreground truncate text-xs", "{row.route}" }
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            aria_label: "Send for {row.cargo}",
                            onclick: move |_| fleet.write().send(id, row.id),
                            "Send"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Detail(vehicle: VehicleView, fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let id = vehicle.id;
    rsx! {
        div { class: "flex flex-col gap-4 p-4",
            div { class: "flex items-start gap-2",
                div { class: "flex min-w-0 flex-1 flex-col",
                    h2 { class: "truncate text-sm font-semibold", "{vehicle.name}" }
                    p { class: "text-muted-foreground text-xs", "{vehicle.kind} {id}" }
                }
                StatusBadge { status: vehicle.status }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close the vehicle",
                    onclick: move |_| fleet.write().selected = None,
                    class: "-me-1.5 -mt-1.5",
                    XIcon {}
                }
            }
            dl { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                div { class: "flex items-center justify-between gap-3 text-[13px]",
                    dt { class: "text-muted-foreground", "Battery" }
                    dd {
                        BatteryMeter { battery: vehicle.battery }
                    }
                }
                Fact { label: "Mission", value: vehicle.mission }
                Fact { label: "To next stop", value: vehicle.left }
            }
            div { class: "grid grid-cols-2 gap-2",
                if vehicle.is_stopped {
                    Button {
                        size: ButtonSize::Sm,
                        onclick: move |_| fleet.write().resume(id),
                        "Resume"
                    }
                } else {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: !vehicle.can_hold,
                        onclick: move |_| fleet.write().hold(id),
                        "Hold"
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: !vehicle.can_return,
                    onclick: move |_| fleet.write().recall(id),
                    "Return to dock"
                }
            }
            if vehicle.can_take {
                Offers { id, fleet }
            }
        }
    }
}
