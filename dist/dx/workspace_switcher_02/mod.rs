use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronsUpDownIcon};
use ndekoui_dioxus::position::Align;

use crate::components::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher_02::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace,
};

const WORKSPACES: [(&str, &str); 24] = [
    ("Halden", "Business"),
    ("Harbor Freight Co", "Team"),
    ("Kestrel Studio", "Team"),
    ("Pine and Oak", "Free"),
    ("Lumen Books", "Free"),
    ("Northlight Dental", "Team"),
    ("Alder Bakery", "Free"),
    ("Birchfield School", "Business"),
    ("Copper Lane Cafe", "Free"),
    ("Drift Surf Club", "Free"),
    ("Elmhurst Clinic", "Business"),
    ("Fable Toys", "Team"),
    ("Granite Works", "Business"),
    ("Hollow Tree Press", "Free"),
    ("Ivory Piano Rooms", "Free"),
    ("Juniper Garden Care", "Team"),
    ("Larkspur Hotel", "Business"),
    ("Marlow Cycles", "Team"),
    ("Nettle Tea House", "Free"),
    ("Orchard Street Dance", "Free"),
    ("Quarry Climbing", "Team"),
    ("Redwood Movers", "Business"),
    ("Saltmarsh Gallery", "Free"),
    ("Tidewater Boats", "Team"),
];

fn plan_of(name: &str) -> &'static str {
    let found = WORKSPACES.iter().find(|(workspace, _)| *workspace == name);
    match found {
        Some((_, plan)) => plan,
        None => WORKSPACES[0].1,
    }
}

fn hint_of(name: &str) -> String {
    format!("{} plan", plan_of(name))
}

#[component]
pub fn WorkspaceSwitcher02() -> Element {
    let mut chosen = use_signal(|| "Marlow Cycles".to_string());
    let mut is_open = use_signal(|| false);
    rsx! {
        div { class: "w-full max-w-72",
            Popover {
                open: is_open(),
                on_open_change: move |(next, _): (bool, OpenChangeReason)| is_open.set(next),
                PopoverTrigger { class: SWITCH_TRIGGER,
                    WorkspaceFace { name: chosen(), hint: hint_of(&chosen()) }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                }
                PopoverContent { align: Align::Start, class: "w-72 p-0",
                    Command { label: "Workspaces",
                        CommandInput { placeholder: "Search 24 workspaces", aria_label: "Search workspaces" }
                        CommandList { class: "max-h-64",
                            CommandEmpty { "No workspace has that name" }
                            CommandGroup { heading: "Workspaces",
                                for (name, plan) in WORKSPACES {
                                    CommandItem {
                                        key: "{name}",
                                        value: name,
                                        on_select: move |_: String| {
                                            chosen.set(name.to_string());
                                            is_open.set(false);
                                        },
                                        MeshTile { seed: name, size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                                        span { class: "min-w-0 flex-1 truncate", "{name}" }
                                        if chosen() == name {
                                            CheckIcon { class: "size-4" }
                                            span { class: "sr-only", "Open now" }
                                        } else {
                                            span { class: "text-muted-foreground text-xs", "{plan}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: "{chosen} is open" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
