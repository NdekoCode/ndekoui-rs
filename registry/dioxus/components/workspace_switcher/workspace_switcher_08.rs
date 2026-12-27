use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, GitBranchIcon};

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;

struct Project {
    name: &'static str,
    branches: &'static [&'static str],
}

struct Team {
    name: &'static str,
    projects: &'static [Project],
}

static TEAMS: [Team; 2] = [
    Team {
        name: "Halden",
        projects: &[
            Project {
                name: "Online store",
                branches: &["main", "price-tags", "summer-sale"],
            },
            Project {
                name: "Warehouse app",
                branches: &["main", "label-printer"],
            },
        ],
    },
    Team {
        name: "Harbor Freight Co",
        projects: &[
            Project {
                name: "Parcel tracking",
                branches: &["main", "map-view"],
            },
            Project {
                name: "Driver app",
                branches: &["main"],
            },
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    team: &'static str,
    project: &'static str,
    branch: &'static str,
}

const START: Place = Place {
    team: "Halden",
    project: "Online store",
    branch: "price-tags",
};

fn team_of(name: &str) -> &'static Team {
    let found = TEAMS.iter().find(|team| team.name == name);
    found.unwrap_or(&TEAMS[0])
}

fn project_of(team: &'static Team, name: &str) -> &'static Project {
    let found = team.projects.iter().find(|project| project.name == name);
    found.unwrap_or(&team.projects[0])
}

fn place_in(team_name: &str, project_name: &str, branch_name: &str) -> Place {
    let team = team_of(team_name);
    let project = project_of(team, project_name);
    let mut branches = project.branches.iter().copied();
    let found = branches.find(|branch| *branch == branch_name);
    Place {
        team: team.name,
        project: project.name,
        branch: found.unwrap_or("main"),
    }
}

fn team_names() -> Vec<&'static str> {
    let names = TEAMS.iter().map(|team| team.name);
    names.collect()
}

fn project_names(place: Place) -> Vec<&'static str> {
    let projects = team_of(place.team).projects.iter();
    let names = projects.map(|project| project.name);
    names.collect()
}

fn branch_names(place: Place) -> Vec<&'static str> {
    let project = project_of(team_of(place.team), place.project);
    project.branches.to_vec()
}

fn message_of(place: Place) -> String {
    format!("{}, {}, branch {}", place.team, place.project, place.branch)
}

const BAR: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-wrap items-center gap-x-0.5 gap-y-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CRUMB: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 min-w-0 max-w-44 items-center gap-1.5 rounded-md px-2 text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const SLASH: &str = "text-muted-foreground/60 text-sm select-none";

#[component]
fn Crumb(
    label: &'static str,
    value: &'static str,
    options: Vec<&'static str>,
    on_choose: EventHandler<String>,
    children: Element,
) -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: CRUMB, aria_label: "{label}, {value}",
                {children}
                span { class: "truncate", "{value}" }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3 shrink-0" }
            }
            DropdownMenuContent { class: "w-56",
                DropdownMenuLabel { "{label}" }
                DropdownMenuRadioGroup { value, on_value_change: move |next: String| on_choose.call(next),
                    for option in options {
                        DropdownMenuRadioItem { key: "{option}", value: option, close_on_click: true, "{option}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn WorkspaceSwitcher08() -> Element {
    let mut place = use_signal(|| START);
    let current = place();
    rsx! {
        nav { aria_label: "Where you are", class: BAR,
            Crumb {
                label: "Organisation",
                value: current.team,
                options: team_names(),
                on_choose: move |name: String| place.set(place_in(&name, "", "")),
                CompanyMark { seed: current.team, size: CompanyMarkSize::Sm, class: "size-4.5 rounded-[5px]" }
            }
            span { aria_hidden: "true", class: SLASH, "/" }
            Crumb {
                label: "Project",
                value: current.project,
                options: project_names(current),
                on_choose: move |name: String| place.set(place_in(current.team, &name, "")),
            }
            span { aria_hidden: "true", class: SLASH, "/" }
            Crumb {
                label: "Branch",
                value: current.branch,
                options: branch_names(current),
                on_choose: move |name: String| {
                    place.set(place_in(current.team, current.project, &name));
                },
                GitBranchIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            LiveRegion { message: message_of(current) }
        }
    }
}
