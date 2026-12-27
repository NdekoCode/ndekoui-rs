use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, TriangleAlertIcon, UnlinkIcon};

use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::model::{Account, Health, Hub, service_named};

const CHEVRON: &str = "transition-transform duration-200 motion-reduce:transition-none";

fn turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn detail_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide the details of";
    }
    "Show the details of"
}

#[component]
pub fn AccountRow(account: Account, hub: Signal<Hub>) -> Element {
    let mut hub = hub;
    let name = account.name;
    let service = service_named(name);
    let is_open = hub.read().opened == Some(name);
    let is_broken = account.health == Health::Broken;
    rsx! {
        li { class: "flex flex-col py-2",
            div { class: "flex items-center gap-3",
                BrandTile { brand: service.brand }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium", "{name}" }
                    if is_broken {
                        p { class: "text-warning-foreground flex items-center gap-1 text-xs",
                            TriangleAlertIcon { class: "size-3.5 shrink-0" }
                            "{account.synced}"
                        }
                    } else {
                        p { class: "text-muted-foreground truncate text-xs", "{account.synced}" }
                    }
                }
                if is_broken {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| hub.write().ask(name),
                        "Renew access"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_expanded: "{is_open}",
                    aria_label: "{detail_label_of(is_open)} {name}",
                    onclick: move |_| hub.write().toggle_open(name),
                    ChevronDownIcon { class: cn(&[CHEVRON, turn_of(is_open)]) }
                }
            }
            Fold { open: is_open,
                div { class: "flex flex-col gap-3 pt-3 pb-1 pl-12",
                    p { class: "text-muted-foreground text-xs", "Connected as {account.owner}. It can:" }
                    ul { class: "flex flex-col gap-1.5",
                        for right in service.rights.iter() {
                            li { key: "{right}", class: "flex items-center gap-2 text-[13px]",
                                CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                                "{right}"
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "text-destructive-ink self-start",
                        onclick: move |_| hub.write().ask_to_leave(name),
                        UnlinkIcon {}
                        "Disconnect"
                    }
                }
            }
        }
    }
}
