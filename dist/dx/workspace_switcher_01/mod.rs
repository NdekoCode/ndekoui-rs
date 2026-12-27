use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, SettingsIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::workspace_switcher_01::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

struct Workspace {
    name: &'static str,
    members: u32,
}

static WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "Halden",
        members: 18,
    },
    Workspace {
        name: "Harbor Freight Co",
        members: 6,
    },
    Workspace {
        name: "Side projects",
        members: 1,
    },
];

fn hint_of(name: &str) -> String {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    let workspace = found.unwrap_or(&WORKSPACES[0]);
    count_text(workspace.members, "member", "members")
}

#[component]
pub fn WorkspaceSwitcher01() -> Element {
    let mut chosen = use_signal(|| WORKSPACES[0].name.to_string());
    rsx! {
        div { class: "w-full max-w-64",
            DropdownMenu {
                DropdownMenuTrigger { class: SWITCH_TRIGGER,
                    WorkspaceFace { name: chosen(), hint: hint_of(&chosen()) }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                }
                DropdownMenuContent { class: "w-64",
                    DropdownMenuLabel { "Workspaces" }
                    DropdownMenuRadioGroup { value: chosen(), on_value_change: move |next: String| chosen.set(next),
                        for option in WORKSPACES.iter() {
                            DropdownMenuRadioItem { key: "{option.name}", value: option.name, close_on_click: true,
                                MeshTile { seed: option.name, size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                                span { class: "min-w-0 flex-1 truncate", "{option.name}" }
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        onclick: move |_| {
                            toast::message("The workspace settings would open here", ToastOptions::new());
                        },
                        SettingsIcon {}
                        "Workspace settings"
                    }
                }
            }
            LiveRegion { message: "{chosen} is open" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
