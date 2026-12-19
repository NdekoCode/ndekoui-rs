pub mod motion_parts;
pub mod project_rows;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FolderPlusIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence, use_swap,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;

use self::motion_parts::fade_presence;
use self::project_rows::{DraftProjectRow, Project, ProjectRow};

const WORKSPACE_NAME: &str = "Mossline";

const EMPTY_SLOT: &str = "empty";

const LIST_SLOT: &str = "list";

const DRAFT_KEY: &str = "draft";

const LIST: &str = "bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A row of the list: the draft a new project is named in, or a project.
#[derive(Clone, PartialEq)]
enum ListRow {
    Draft,
    Project(Project),
}

fn project_count_of(count: usize) -> String {
    if count == 0 {
        return "No projects".to_string();
    }
    if count == 1 {
        return "1 project".to_string();
    }
    format!("{count} projects")
}

fn slot_of(shows_list: bool) -> &'static str {
    if shows_list {
        return LIST_SLOT;
    }
    EMPTY_SLOT
}

fn row_key_of(row: &ListRow) -> String {
    match row {
        ListRow::Draft => DRAFT_KEY.to_string(),
        ListRow::Project(project) => project.id.clone(),
    }
}

fn list_rows_of(is_creating: bool, projects: &[Project]) -> Vec<ListRow> {
    let mut rows = Vec::new();
    if is_creating {
        rows.push(ListRow::Draft);
    }
    let project_rows = projects.iter().cloned().map(ListRow::Project);
    rows.extend(project_rows);
    rows
}

/// A list that leaves keeps the rows it last drew, as React keeps the
/// element it rendered last while it leaves.
fn kept_rows_of(current: Vec<ListRow>, previous: &[ListRow]) -> Vec<ListRow> {
    if !current.is_empty() {
        return current;
    }
    previous.to_vec()
}

#[component]
fn EmptyProjects(on_create: EventHandler<()>) -> Element {
    rsx! {
        div { class: "hairline-border border-foreground/20 flex flex-col items-center rounded-xl border-dashed px-6 py-12 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                FolderPlusIcon {}
            }
            p { class: "text-muted-foreground mt-4 max-w-sm text-[13px] text-balance",
                "{WORKSPACE_NAME} has no projects yet, create one to group the tasks behind a goal"
            }
            Button { onclick: move |_| on_create.call(()), class: "mt-4",
                PlusIcon {}
                "Create project"
            }
        }
    }
}

/// The rows of the list, the draft first while a project is being named.
#[component]
fn ProjectList(
    projects: Signal<Vec<Project>>,
    is_creating: Signal<bool>,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_delete: EventHandler<String>,
) -> Element {
    let mut kept_rows = use_hook(|| CopyValue::new(Vec::<ListRow>::new()));
    let current = list_rows_of(is_creating(), &projects.read());
    let shown_rows = kept_rows_of(current, &kept_rows.peek());
    *kept_rows.write() = shown_rows.clone();
    let rows = use_presence_list(&shown_rows, row_key_of, PresenceMode::Sync);
    let list_rows = rows.rows();
    rsx! {
        for row in list_rows {
            {
                match row.item {
                    ListRow::Draft => rsx! {
                        DraftProjectRow {
                            key: "{row.key}",
                            presence: row.presence,
                            on_create,
                            on_cancel,
                        }
                    },
                    ListRow::Project(project) => rsx! {
                        ProjectRow {
                            key: "{row.key}",
                            project,
                            presence: row.presence,
                            on_delete,
                        }
                    },
                }
            }
        }
    }
}

/// The slot below the header, fading between the empty state and the list.
#[component]
fn SwapSlot(
    slot: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    projects: Signal<Vec<Project>>,
    is_creating: Signal<bool>,
    on_start: EventHandler<()>,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_delete: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    if slot == EMPTY_SLOT {
        return rsx! {
            div {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                EmptyProjects { on_create: on_start }
            }
        };
    }
    rsx! {
        ul {
            aria_label: "Projects",
            class: LIST,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ProjectList {
                projects,
                is_creating,
                on_create,
                on_cancel,
                on_delete,
            }
        }
    }
}

/// A project list with nothing in it yet: one sentence on what is missing and
/// the action that adds the first project, which then takes the place of the
/// empty slot.
#[component]
pub fn EmptyStates01() -> Element {
    let mut projects = use_signal(Vec::<Project>::new);
    let mut is_creating = use_signal(|| false);
    let mut next_id = use_signal(|| 1_u32);
    let has_projects = !projects.read().is_empty();
    let shows_list = has_projects || is_creating();
    let slot = slot_of(shows_list);
    let count = project_count_of(projects.read().len());
    let swap = use_swap(&slot, |slot: &&'static str| *slot);
    let swap_rows = swap.rows();
    let swap_motion = fade_presence();
    let start_creating = move |()| is_creating.set(true);
    let cancel_creating = move |()| is_creating.set(false);
    let create = move |name: String| {
        let number = *next_id.peek();
        let id = format!("project-{number}");
        let project = Project { id, name };
        projects.with_mut(|current| current.insert(0, project));
        next_id += 1;
        is_creating.set(false);
    };
    let remove = move |project_id: String| {
        projects.with_mut(|current| current.retain(|project| project.id != project_id));
    };
    rsx! {
        div { class: "bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10",
            div { class: "mx-auto max-w-2xl",
                div { class: "flex h-8 items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h1 { class: "text-sm font-semibold", "Projects" }
                        p { class: "text-muted-foreground text-xs", "{count}" }
                    }
                    if has_projects {
                        Button {
                            onclick: move |_| is_creating.set(true),
                            disabled: is_creating(),
                            PlusIcon {}
                            "New project"
                        }
                    }
                }
                AnimatedSize { class: "mt-5",
                    div { class: "relative",
                        for row in swap_rows {
                            SwapSlot {
                                key: "{row.key}",
                                slot: row.item,
                                presence: row.presence,
                                motion: swap_motion,
                                projects,
                                is_creating,
                                on_start: start_creating,
                                on_create: create,
                                on_cancel: cancel_creating,
                                on_delete: remove,
                            }
                        }
                    }
                }
            }
        }
    }
}
