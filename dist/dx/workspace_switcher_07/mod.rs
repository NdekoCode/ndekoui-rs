use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, UndoIcon};

use crate::components::button::{Button, ButtonVariant};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::workspace_switcher_07::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace,
};

struct Workspace {
    name: &'static str,
    seen: &'static str,
}

static WORKSPACES: [Workspace; 9] = [
    Workspace {
        name: "Alder Bakery",
        seen: "In March",
    },
    Workspace {
        name: "Elmhurst Clinic",
        seen: "Last month",
    },
    Workspace {
        name: "Halden",
        seen: "Just now",
    },
    Workspace {
        name: "Harbor Freight Co",
        seen: "20 min ago",
    },
    Workspace {
        name: "Juniper Garden Care",
        seen: "Last week",
    },
    Workspace {
        name: "Kestrel Studio",
        seen: "Yesterday",
    },
    Workspace {
        name: "Larkspur Hotel",
        seen: "In June",
    },
    Workspace {
        name: "Lumen Books",
        seen: "Never opened",
    },
    Workspace {
        name: "Pine and Oak",
        seen: "On Monday",
    },
];

const FIRST_RECENT: [&str; 3] = ["Halden", "Harbor Freight Co", "Kestrel Studio"];

const RECENT_COUNT: usize = 3;

fn seen_of(name: &str) -> &'static str {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    match found {
        Some(workspace) => workspace.seen,
        None => WORKSPACES[0].seen,
    }
}

fn moved_to_front(recent: &[&'static str], name: &'static str) -> Vec<&'static str> {
    let mut next = vec![name];
    let others = recent.iter().copied().filter(|other| *other != name);
    next.extend(others);
    next.truncate(RECENT_COUNT);
    next
}

fn rest_of(recent: &[&'static str]) -> Vec<&'static str> {
    let names = WORKSPACES.iter().map(|workspace| workspace.name);
    let rest = names.filter(|name| !recent.contains(name));
    rest.collect()
}

fn time_of(index: usize, name: &str) -> &'static str {
    if index == 0 {
        return "Open now";
    }
    seen_of(name)
}

const KEY: &str = "text-muted-foreground ml-auto text-xs";

#[component]
pub fn WorkspaceSwitcher07() -> Element {
    let mut recent = use_signal(|| FIRST_RECENT.to_vec());
    let current = recent.read().first().copied().unwrap_or(FIRST_RECENT[0]);
    let previous = recent.read().get(1).copied();
    let rest = rest_of(&recent.read());
    let mut open_workspace = move |name: &'static str| {
        let next = moved_to_front(&recent.peek(), name);
        recent.set(next);
    };
    rsx! {
        div { class: "flex w-full max-w-72 flex-col gap-2",
            DropdownMenu {
                DropdownMenuTrigger { class: SWITCH_TRIGGER,
                    WorkspaceFace { name: current, hint: "Open now" }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                }
                DropdownMenuContent { class: "max-h-80 w-72 overflow-y-auto",
                    DropdownMenuGroup {
                        DropdownMenuGroupLabel { "Recent" }
                        for (index, name) in recent().into_iter().enumerate() {
                            DropdownMenuItem { key: "recent-{name}", onclick: move |_| open_workspace(name),
                                MeshTile { seed: name, size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                                span { class: "min-w-0 flex-1 truncate", "{name}" }
                                span { class: KEY, "{time_of(index, name)}" }
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuGroupLabel { "All the others" }
                        for name in rest {
                            DropdownMenuItem { key: "rest-{name}", onclick: move |_| open_workspace(name),
                                MeshTile { seed: name, size: MeshTileSize::Sm, class: "size-5 rounded-sm" }
                                span { class: "min-w-0 flex-1 truncate", "{name}" }
                            }
                        }
                    }
                }
            }
            if let Some(previous) = previous {
                Button {
                    variant: ButtonVariant::Ghost,
                    class: "text-muted-foreground self-start",
                    onclick: move |_| open_workspace(previous),
                    UndoIcon {}
                    "Back to {previous}"
                }
            }
            LiveRegion { message: "{current} is open" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
