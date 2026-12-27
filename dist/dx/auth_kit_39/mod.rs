use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, RefreshCwIcon, TriangleAlertIcon};

use crate::components::auth_kit_39::parts::account_kit::{
    ASSIGNABLE_ROLES, AccountPanel, PANEL_FOOT, ROW, RowText,
};
use crate::components::use_timeouts::use_timeouts;
use crate::components::recipes::ControlSize;
use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

const SYNC_MS: u64 = 1700;

const NO_ACCESS: &str = "none";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Group {
    name: &'static str,
    people: usize,
    role: &'static str,
}

const GROUPS: [Group; 4] = [
    Group {
        name: "Design and research",
        people: 8,
        role: "member",
    },
    Group {
        name: "IT administrators",
        people: 2,
        role: "admin",
    },
    Group {
        name: "Accounting",
        people: 1,
        role: "viewer",
    },
    Group {
        name: "Freelancers and external partners",
        people: 5,
        role: NO_ACCESS,
    },
];

const SKIPPED: [(&str, &str); 2] = [
    ("Juno Hask", "No email in the directory"),
    ("Lena Marsh", "Same email as Priya Sandhill"),
];

type Roles = [&'static str; GROUPS.len()];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SyncState {
    Idle,
    Running,
    Fresh,
    Paused,
}

fn first_roles() -> Roles {
    GROUPS.map(|group| group.role)
}

fn tone_of(sync: SyncState) -> StatusOrbTone {
    match sync {
        SyncState::Running => StatusOrbTone::Loading,
        SyncState::Paused => StatusOrbTone::Neutral,
        _ => StatusOrbTone::Success,
    }
}

fn title_of(sync: SyncState) -> &'static str {
    match sync {
        SyncState::Running => "Syncing now",
        SyncState::Paused => "Sync is paused",
        _ => "In sync",
    }
}

fn line_of(sync: SyncState) -> &'static str {
    match sync {
        SyncState::Idle => "Last run 14 minutes ago, next one in 46 minutes",
        SyncState::Running => "Reading groups and people from your directory",
        SyncState::Fresh => "Last run just now, next one in an hour",
        SyncState::Paused => "People who leave your company keep their access here",
    }
}

fn mapped_people_of(roles: &Roles) -> usize {
    let mut people = 0;
    for (index, group) in GROUPS.iter().enumerate() {
        if roles[index] != NO_ACCESS {
            people += group.people;
        }
    }
    people
}

fn unmapped_count_of(roles: &Roles) -> usize {
    roles.iter().filter(|role| **role == NO_ACCESS).count()
}

fn unmapped_line_of(count: usize) -> String {
    let groups = count_of(count, "group has", Some("groups have"));
    format!("{groups} no role. Those people cannot sign in.")
}

fn role_items() -> Vec<ItemLabel> {
    let mut items = vec![ItemLabel::new(NO_ACCESS, "No access")];
    for role in ASSIGNABLE_ROLES {
        items.push(ItemLabel::new(role.value(), role.label()));
    }
    items
}

fn role_named(value: Option<String>) -> &'static str {
    let picked = value.unwrap_or_default();
    let mut roles = ASSIGNABLE_ROLES.iter().map(|role| role.value());
    let found = roles.find(|role| *role == picked);
    found.unwrap_or(NO_ACCESS)
}

fn sync_icon_class_of(sync: SyncState) -> &'static str {
    if sync == SyncState::Running {
        return "size-3.5 animate-spin";
    }
    "size-3.5"
}

#[component]
fn GroupRow(group: Group, role: &'static str, on_role: EventHandler<&'static str>) -> Element {
    rsx! {
        li { class: ROW,
            RowText { title: group.name, line: count_of(group.people, "person", Some("people")) }
            Select {
                items: role_items(),
                value: Some(role.to_string()),
                on_value_change: move |value: Option<String>| on_role.call(role_named(value)),
                SelectTrigger {
                    size: ControlSize::Sm,
                    aria_label: "Role for {group.name}",
                    class: "w-30 shrink-0",
                    SelectValue {}
                }
                SelectContent { align: Align::End,
                    SelectItem { value: NO_ACCESS, "No access" }
                    for option in ASSIGNABLE_ROLES {
                        SelectItem { key: "{option.value()}", value: option.value(), {option.label()} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit39() -> Element {
    let mut sync = use_signal(|| SyncState::Idle);
    let mut roles = use_signal(first_roles);
    let mut shows_skipped = use_signal(|| false);
    let timeouts = use_timeouts();
    let current = sync();
    let current_roles = roles();
    let unmapped = unmapped_count_of(&current_roles);
    let mapped = mapped_people_of(&current_roles);
    let is_paused = current == SyncState::Paused;
    let is_running = current == SyncState::Running;
    let run = move |_: MouseEvent| {
        sync.set(SyncState::Running);
        timeouts.schedule(move || sync.set(SyncState::Fresh), SYNC_MS);
    };
    let toggle_pause = move |_: MouseEvent| {
        if is_paused {
            sync.set(SyncState::Running);
            timeouts.schedule(move || sync.set(SyncState::Fresh), SYNC_MS);
            return;
        }
        timeouts.clear_all();
        sync.set(SyncState::Paused);
    };

    rsx! {
        AccountPanel {
            class: "max-w-2xl",
            title: "Directory sync",
            line: "People and roles follow the groups of your company directory",
            div { class: "bg-foreground/[0.03] mx-4 mb-3 flex flex-wrap items-center gap-3 rounded-lg p-3 sm:mx-5",
                div { role: "status", class: "flex min-w-0 flex-1 basis-56 items-start gap-3",
                    StatusOrb { tone: tone_of(current) }
                    RowText { title: title_of(current), line: line_of(current) }
                }
                div { class: "flex gap-1.5",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: toggle_pause,
                        if is_paused {
                            PlayIcon { class: "size-3.5" }
                            "Resume"
                        } else {
                            PauseIcon { class: "size-3.5" }
                            "Pause"
                        }
                    }
                    if !is_paused {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            disabled: is_running,
                            onclick: run,
                            RefreshCwIcon { class: sync_icon_class_of(current) }
                            "Sync now"
                        }
                    }
                }
            }
            ul { class: "hairline-divide-y divide-border flex flex-col",
                for (index, group) in GROUPS.into_iter().enumerate() {
                    GroupRow {
                        key: "{group.name}",
                        group,
                        role: current_roles[index],
                        on_role: move |role: &'static str| roles.write()[index] = role,
                    }
                }
            }
            Fold { open: unmapped > 0,
                p { role: "status", class: "text-warning-foreground flex items-start gap-2 px-4 py-3 text-xs text-pretty sm:px-5",
                    TriangleAlertIcon { class: "size-4 shrink-0" }
                    {unmapped_line_of(unmapped)}
                }
            }
            Fold { open: shows_skipped(), id: "auth-kit-39-skipped",
                ul { class: "bg-foreground/[0.03] mx-4 mb-3 flex flex-col gap-3 rounded-lg p-3 sm:mx-5",
                    for (name, reason) in SKIPPED {
                        li { key: "{name}", class: "flex items-center gap-3",
                            Avatar { seed: name, class: "size-7" }
                            RowText { title: name, line: reason }
                        }
                    }
                }
            }
            div { class: PANEL_FOOT,
                span { class: "tabular-nums", {count_of(mapped, "person with access", Some("people with access"))} }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "aria-expanded": shows_skipped(),
                    "aria-controls": "auth-kit-39-skipped",
                    onclick: move |_| shows_skipped.toggle(),
                    if shows_skipped() {
                        "Hide the 2 people skipped"
                    } else {
                        "See the 2 people skipped"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
