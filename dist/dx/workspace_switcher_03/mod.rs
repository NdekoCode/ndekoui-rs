use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ChevronRightIcon, ChevronsUpDownIcon};
use ndekoui_dioxus::position::Align;

use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher_03::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

struct Organisation {
    name: &'static str,
    projects: &'static [&'static str],
}

static ORGANISATIONS: [Organisation; 4] = [
    Organisation {
        name: "Halden",
        projects: &[
            "Online store",
            "Warehouse app",
            "Brand site",
            "Price engine",
        ],
    },
    Organisation {
        name: "Harbor Freight Co",
        projects: &["Parcel tracking", "Driver app"],
    },
    Organisation {
        name: "Kestrel Studio",
        projects: &["Portfolio"],
    },
    Organisation {
        name: "Side projects",
        projects: &[],
    },
];

fn organisation_of(name: &str) -> &'static Organisation {
    let found = ORGANISATIONS
        .iter()
        .find(|organisation| organisation.name == name);
    found.unwrap_or(&ORGANISATIONS[0])
}

fn project_count_of(organisation: &Organisation) -> String {
    let count = organisation.projects.len() as u32;
    count_text(count, "project", "projects")
}

const PANES: &str = "grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)]";

const PANE: &str = "flex max-h-72 min-h-52 flex-col gap-px overflow-y-auto p-1.5";

const HEADING: &str = "text-muted-foreground px-2 py-1.5 text-xs font-medium";

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.07] flex h-8 w-full shrink-0 items-center gap-2 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-3.5 [&_svg]:shrink-0";

const NO_PROJECT: &str = "text-muted-foreground flex flex-1 items-center justify-center px-3 text-center text-xs text-balance";

#[component]
pub fn WorkspaceSwitcher03() -> Element {
    let mut is_open = use_signal(|| false);
    let mut shown = use_signal(|| ORGANISATIONS[0].name);
    let mut owner = use_signal(|| ORGANISATIONS[0].name);
    let mut project = use_signal(|| ORGANISATIONS[0].projects[1]);
    let organisation = organisation_of(shown());
    let has_projects = !organisation.projects.is_empty();
    let follow_open = move |(next, _): (bool, OpenChangeReason)| {
        is_open.set(next);
        if next {
            shown.set(owner());
        }
    };
    rsx! {
        div { class: "w-full max-w-72",
            Popover { open: is_open(), on_open_change: follow_open,
                PopoverTrigger { class: SWITCH_TRIGGER,
                    WorkspaceFace { name: project(), hint: owner() }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                }
                PopoverContent { align: Align::Start, class: "w-[min(26rem,calc(100vw-2rem))] p-0",
                    div { class: PANES,
                        div { role: "group", aria_label: "Organisations", class: PANE,
                            p { class: HEADING, "Organisations" }
                            for option in ORGANISATIONS.iter() {
                                button {
                                    key: "{option.name}",
                                    r#type: "button",
                                    aria_pressed: (shown() == option.name).to_string(),
                                    class: ROW,
                                    onclick: move |_| shown.set(option.name),
                                    MeshTile { seed: option.name, size: MeshTileSize::Sm, class: "size-4 rounded-[4px]" }
                                    span { class: "min-w-0 flex-1 truncate", "{option.name}" }
                                    ChevronRightIcon {}
                                }
                            }
                        }
                        div { role: "group", aria_label: "Projects of {organisation.name}", class: cn(&[PANE, "bg-foreground/[0.03]"]),
                            p { class: HEADING, "{project_count_of(organisation)}" }
                            for option in organisation.projects.iter().copied() {
                                button {
                                    key: "{organisation.name}-{option}",
                                    r#type: "button",
                                    aria_pressed: (project() == option).to_string(),
                                    class: ROW,
                                    onclick: move |_| {
                                        project.set(option);
                                        owner.set(shown());
                                        is_open.set(false);
                                    },
                                    span { class: "min-w-0 flex-1 truncate", "{option}" }
                                    if project() == option {
                                        CheckIcon {}
                                    }
                                }
                            }
                            if !has_projects {
                                p { class: NO_PROJECT, "This organisation has no project yet" }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: "{project} in {owner} is open" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
