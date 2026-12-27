use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LaptopIcon, SmartphoneIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};

use super::console::Console;
use super::data::{Ask, Device};
use super::panel::{PanelRow, RowMark, RowPanel};

#[component]
fn DeviceRow(console: Console, device: Device) -> Element {
    let id = device.id;
    let name = device.name;
    rsx! {
        PanelRow {
            lead: rsx! {
                RowMark {
                    if device.is_phone {
                        SmartphoneIcon { class: "size-4" }
                    } else {
                        LaptopIcon { class: "size-4" }
                    }
                }
            },
            title: name,
            line: "{device.place}, {device.seen}",
            if device.is_current {
                Badge { variant: BadgeVariant::Success, "This device" }
            } else {
                Button {
                    variant: ButtonVariant::Outline,
                    aria_label: "Sign out {name}",
                    onclick: move |_| console.sign_out_device(id, name),
                    "Sign out"
                }
            }
        }
    }
}

#[component]
pub fn SessionsPage(console: Console) -> Element {
    let devices = console.devices.cloned();
    let is_alone = devices.len() == 1;
    rsx! {
        RowPanel { label: "Signed-in devices",
            for device in devices {
                DeviceRow { key: "{device.id}", console, device }
            }
        }
        div { class: "flex flex-wrap items-center justify-between gap-3",
            p { aria_live: "polite", class: "text-muted-foreground text-[13px]",
                if is_alone {
                    "Only this device is signed in."
                } else {
                    "Do you see a device you do not know? Sign it out, then change your password."
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                disabled: is_alone,
                onclick: move |_| console.ask_about(Ask::SignOutOthers),
                "Sign out the others"
            }
        }
    }
}
