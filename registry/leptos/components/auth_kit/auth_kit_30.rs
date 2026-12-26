use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, LockIcon, MinusIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{AccountPanel, PANEL_FOOT};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::segments::{Segment, Segments};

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
fn PermissionRow(index: usize, grants: RwSignal<Grants>, picked: RwSignal<usize>) -> impl IntoView {
    let permission = PERMISSIONS[index];
    let heading = starts_group(index).then(|| {
        view! {
            <h3 class="text-muted-foreground px-4 pt-4 pb-1 text-xs font-medium sm:px-5">
                {permission.group}
            </h3>
        }
    });
    let cells = (0..ROLE_COUNT).map(move |role| {
        let is_checked = Signal::derive(move || grants.with(|grants| grants[index][role]));
        let change = move |is_on: bool| {
            let current = grants.get_untracked();
            grants.set(changed(current, index, role, is_on));
        };
        let content = if role == OWNER {
            view! {
                <CheckIcon class="text-muted-foreground size-4" />
                <span class="sr-only">"Always on"</span>
            }
            .into_any()
        } else {
            view! {
                <Checkbox
                    attr:aria-label=checkbox_label_of(index, role)
                    checked=is_checked
                    on_checked_change=change
                />
            }
            .into_any()
        };
        view! { <div class=move || cell_class_of(role, picked.get())>{content}</div> }
    });
    view! {
        {heading}
        <div class=cn(
            &[GRID, "hover:bg-foreground/[0.02] px-4 transition-colors duration-150 sm:px-5"],
        )>
            <div class="flex min-w-0 flex-col gap-0.5 py-2 pe-3">
                <span class="font-medium">{permission.title}</span>
                <span class="text-muted-foreground text-xs text-pretty">
                    {needs_line_of(permission)}
                </span>
            </div>
            {cells.collect_view()}
        </div>
    }
}

#[component]
pub fn AuthKit30() -> impl IntoView {
    let saved = RwSignal::new(DEFAULTS);
    let grants = RwSignal::new(DEFAULTS);
    let picked = RwSignal::new(1_usize);
    let change_count = Memo::new(move |_| {
        let before = saved.get();
        grants.with(|grants| change_count_of(grants, &before))
    });
    let has_changes = Signal::derive(move || change_count.get() > 0);
    let picked_name = Signal::derive(move || ROLES[picked.get()].to_string());
    let pick = move |name: String| picked.set(role_index_of(&name));
    let save = move |_: ev::MouseEvent| {
        saved.set(grants.get_untracked());
        toast::success("Permissions saved", ToastOptions::new());
    };
    let discard = move |_: ev::MouseEvent| grants.set(saved.get_untracked());
    let heads = ROLES.iter().map(|role| {
        let lock = (*role == ROLES[OWNER]).then(|| view! { <LockIcon class="size-3" /> });
        view! {
            <span class="flex items-center justify-center gap-1 py-2">{lock} {*role}</span>
        }
    });
    let rows = (0..PERMISSIONS.len())
        .map(move |index| view! { <PermissionRow index=index grants=grants picked=picked /> });

    view! {
        <AccountPanel
            class="max-w-3xl"
            title="Roles and permissions"
            line="What each role can do in Fernhollow"
        >
            <div class="px-4 pb-1 sm:hidden">
                <Segments
                    value=picked_name
                    segments=segments()
                    label="Role"
                    on_value_change=pick
                />
            </div>
            <div class=cn(
                &[GRID, "text-muted-foreground hidden px-5 text-xs font-medium sm:grid"],
            )>
                <span>"Permission"</span>
                {heads.collect_view()}
            </div>
            <div class="flex flex-col pb-3">{rows.collect_view()}</div>
            <Fold open=has_changes>
                <div class=PANEL_FOOT>
                    <span aria-live="polite" class="flex items-center gap-1.5 tabular-nums">
                        <MinusIcon class="text-warning-foreground size-3.5" />
                        {move || count_of(change_count.get(), "unsaved change", None)}
                    </span>
                    <div class="flex items-center gap-1.5">
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=discard
                        >
                            "Discard"
                        </Button>
                        <Button size=ButtonSize::Sm class="rounded-md" on_click=save>
                            "Save permissions"
                        </Button>
                    </div>
                </div>
            </Fold>
        </AccountPanel>
    }
}
