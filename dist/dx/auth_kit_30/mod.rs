use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, LockIcon, MinusIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_30::parts::account_kit::{AccountPanel, PANEL_FOOT};
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::checkbox::Checkbox;
use crate::components::segments::{Segment, Segments};

const ROLES: [&str; 4] = ["Owner", "Admin", "Member", "Viewer"];

const ROLE_COUNT: usize = ROLES.len();

const OWNER: usize = 0;

const GRID: &str = "grid grid-cols-[minmax(0,1fr)_3.5rem] items-center sm:grid-cols-[minmax(0,1fr)_repeat(4,4.75rem)]";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Permission {
    group: &'static str,
    title: &'static str,
    line: &'static str,
    needs: Option<usize>,
}

const PERMISSIONS: [Permission; 8] = [
    Permission {
        group: "Projects",
        title: "See projects",
        line: "Open every project that is not private",
        needs: None,
    },
    Permission {
        group: "Projects",
        title: "Edit projects",
        line: "Create, rename and change content",
        needs: Some(0),
    },
    Permission {
        group: "Projects",
        title: "Delete projects",
        line: "Deleted projects stay 30 days in the bin",
        needs: Some(1),
    },
    Permission {
        group: "People",
        title: "See members",
        line: "Names, emails and roles",
        needs: None,
    },
    Permission {
        group: "People",
        title: "Invite and remove",
        line: "Anyone except the owner",
        needs: Some(3),
    },
    Permission {
        group: "Organisation",
        title: "Read the audit log",
        line: "Who did what, for the last 90 days",
        needs: None,
    },
    Permission {
        group: "Organisation",
        title: "Manage sign in",
        line: "Single sign-on, domains and two-factor",
        needs: Some(5),
    },
    Permission {
        group: "Organisation",
        title: "Manage billing",
        line: "Plan, card and invoices",
        needs: None,
    },
];

type Grants = [[bool; ROLE_COUNT]; PERMISSIONS.len()];

const DEFAULTS: Grants = [
    [true, true, true, true],
    [true, true, true, false],
    [true, true, false, false],
    [true, true, true, true],
    [true, true, false, false],
    [true, true, false, false],
    [true, true, false, false],
    [true, false, false, false],
];

fn starts_group(index: usize) -> bool {
    if index == 0 {
        return true;
    }
    PERMISSIONS[index].group != PERMISSIONS[index - 1].group
}

fn granted(grants: Grants, permission: usize, role: usize) -> Grants {
    let mut next = grants;
    let mut current = Some(permission);
    while let Some(index) = current {
        next[index][role] = true;
        current = PERMISSIONS[index].needs;
    }
    next
}

fn revoked(grants: Grants, permission: usize, role: usize) -> Grants {
    let mut next = grants;
    next[permission][role] = false;
    for (index, candidate) in PERMISSIONS.iter().enumerate() {
        let is_orphan = candidate.needs.is_some_and(|needed| !next[needed][role]);
        if is_orphan {
            next[index][role] = false;
        }
    }
    next
}

fn changed(grants: Grants, permission: usize, role: usize, is_on: bool) -> Grants {
    if is_on {
        return granted(grants, permission, role);
    }
    revoked(grants, permission, role)
}

fn change_count_of(grants: &Grants, saved: &Grants) -> usize {
    let current = grants.iter().flatten();
    let before = saved.iter().flatten();
    let pairs = current.zip(before);
    pairs.filter(|(now, then)| now != then).count()
}

fn cell_class_of(role: usize, picked: usize) -> &'static str {
    if role == picked {
        return "flex min-h-11 items-center justify-center";
    }
    "hidden min-h-11 items-center justify-center sm:flex"
}

fn segments() -> Vec<Segment> {
    ROLES
        .iter()
        .map(|role| Segment::new(*role, *role))
        .collect()
}

fn role_index_of(name: &str) -> usize {
    let index = ROLES.iter().position(|role| *role == name);
    index.unwrap_or(OWNER)
}

fn checkbox_label_of(permission: usize, role: usize) -> String {
    format!("{}: {}", ROLES[role], PERMISSIONS[permission].title)
}

fn needs_line_of(permission: Permission) -> String {
    let Some(needed) = permission.needs else {
        return permission.line.to_string();
    };
    let needed_title = PERMISSIONS[needed].title.to_lowercase();
    format!("{}. Needs {needed_title}", permission.line)
}

#[component]
fn PermissionRow(
    index: usize,
    grants: Grants,
    picked: usize,
    on_change: EventHandler<(usize, usize, bool)>,
) -> Element {
    let permission = PERMISSIONS[index];
    rsx! {
        if starts_group(index) {
            h3 { class: "text-muted-foreground px-4 pt-4 pb-1 text-xs font-medium sm:px-5",
                "{permission.group}"
            }
        }
        div { class: cn(&[GRID, "hover:bg-foreground/[0.02] px-4 transition-colors duration-150 sm:px-5"]),
            div { class: "flex min-w-0 flex-col gap-0.5 py-2 pe-3",
                span { class: "font-medium", "{permission.title}" }
                span { class: "text-muted-foreground text-xs text-pretty", {needs_line_of(permission)} }
            }
            for role in 0..ROLE_COUNT {
                div { key: "{role}", class: cell_class_of(role, picked),
                    if role == OWNER {
                        CheckIcon { class: "text-muted-foreground size-4" }
                        span { class: "sr-only", "Always on" }
                    } else {
                        Checkbox {
                            aria_label: checkbox_label_of(index, role),
                            checked: grants[index][role],
                            on_checked_change: move |is_on: bool| on_change.call((index, role, is_on)),
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit30() -> Element {
    let mut saved = use_signal(|| DEFAULTS);
    let mut grants = use_signal(|| DEFAULTS);
    let mut picked = use_signal(|| 1_usize);
    let change_count = change_count_of(&grants.read(), &saved.read());
    let has_changes = change_count > 0;
    let change = move |(permission, role, is_on): (usize, usize, bool)| {
        let current = *grants.peek();
        grants.set(changed(current, permission, role, is_on));
    };
    let save = move |_: MouseEvent| {
        let current = *grants.peek();
        saved.set(current);
        toast::success("Permissions saved", ToastOptions::new());
    };
    let discard = move |_: MouseEvent| {
        let before = *saved.peek();
        grants.set(before);
    };

    rsx! {
        AccountPanel {
            class: "max-w-3xl",
            title: "Roles and permissions",
            line: "What each role can do in Fernhollow",
            div { class: "px-4 pb-1 sm:hidden",
                Segments {
                    value: ROLES[picked()],
                    segments: segments(),
                    label: "Role",
                    on_value_change: move |name: String| picked.set(role_index_of(&name)),
                }
            }
            div { class: cn(&[GRID, "text-muted-foreground hidden px-5 text-xs font-medium sm:grid"]),
                span { "Permission" }
                for role in ROLES {
                    span { key: "{role}", class: "flex items-center justify-center gap-1 py-2",
                        if role == ROLES[OWNER] {
                            LockIcon { class: "size-3" }
                        }
                        "{role}"
                    }
                }
            }
            div { class: "flex flex-col pb-3",
                for index in 0..PERMISSIONS.len() {
                    PermissionRow {
                        key: "{index}",
                        index,
                        grants: grants(),
                        picked: picked(),
                        on_change: change,
                    }
                }
            }
            Fold { open: has_changes,
                div { class: PANEL_FOOT,
                    span { "aria-live": "polite", class: "flex items-center gap-1.5 tabular-nums",
                        MinusIcon { class: "text-warning-foreground size-3.5" }
                        {count_of(change_count, "unsaved change", None)}
                    }
                    div { class: "flex items-center gap-1.5",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: discard,
                            "Discard"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            onclick: save,
                            "Save permissions"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
