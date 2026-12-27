use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, UnlinkIcon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};

use super::model::{Hub, service_named};

#[component]
pub fn ConsentDialog(hub: Signal<Hub>) -> Element {
    let mut hub = hub;
    let asked = hub.read().consent;
    let is_working = hub.read().working.is_some();
    let service = service_named(hub.read().asked);
    rsx! {
        Dialog {
            open: asked.is_some(),
            on_open_change: move |next: bool| {
                if !next {
                    hub.write().stop_asking();
                }
            },
            DialogContent { class: "max-w-sm",
                DialogHeader {
                    BrandTile { brand: service.brand }
                    DialogTitle { "Connect {service.name}" }
                    DialogDescription { "Loom will be able to do this, and nothing else." }
                }
                ul { class: "flex flex-col gap-2",
                    for right in service.rights.iter() {
                        li { key: "{right}", class: "flex items-center gap-2 text-[13px]",
                            CheckIcon { class: "text-success-foreground size-4 shrink-0" }
                            "{right}"
                        }
                    }
                }
                DialogFooter {
                    Button {
                        variant: ButtonVariant::Ghost,
                        disabled: is_working,
                        onclick: move |_| hub.write().stop_asking(),
                        "Not now"
                    }
                    Button {
                        disabled: is_working,
                        aria_busy: "{is_working}",
                        onclick: move |_| hub.write().allow(),
                        if is_working {
                            "Connecting"
                        } else {
                            "Allow and connect"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DisconnectDialog(hub: Signal<Hub>) -> Element {
    let mut hub = hub;
    let leaving = hub.read().leaving;
    let name = hub.read().asked;
    rsx! {
        AlertDialog {
            open: leaving.is_some(),
            on_open_change: move |next: bool| {
                if !next {
                    hub.write().leaving = None;
                }
            },
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Disconnect {name}" }
                    AlertDialogDescription { "Links already in your tasks stay, but they stop updating for everyone." }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Stay connected" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| hub.write().disconnect(),
                        UnlinkIcon {}
                        "Disconnect"
                    }
                }
            }
        }
    }
}
