pub mod column_labels;
pub mod data;
pub mod draft_row;
pub mod empty_list;
pub mod filter_menu;
pub mod motion_parts;
pub mod property_menus;
pub mod scope_switch;
pub mod search_field;
pub mod task_glyphs;
pub mod task_grid;
pub mod task_group;
pub mod task_model;
pub mod task_row;
pub mod use_delayed_placement;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};

use crate::components::ui::button::Button;

use self::column_labels::ColumnLabels;
use self::data::{IssueTypeId, PriorityId, StatusId, Task, first_tasks};
use self::empty_list::{FilteredEmpty, ScopeEmpty};
use self::filter_menu::FilterMenu;
use self::motion_parts::fade_presence;
use self::scope_switch::ScopeSwitch;
use self::search_field::SearchField;
use self::task_group::TaskGroup;
use self::task_model::{
    FilterKey, Filters, Scope, TaskGroupData, count_label, groups_of, is_filtering, is_in_scope,
    matches_filters, matches_search, next_task_number_of, patched_tasks, scope_counts_of,
    toggled_filters, toggled_ids,
};
use self::task_row::TaskRowHandlers;
use self::use_delayed_placement::{DelayedPlacement, use_delayed_placement};

const NEW_TASK_STATUS: StatusId = StatusId::Todo;

/// What the empty result of a search or filters tells.
#[derive(Clone, PartialEq)]
struct FilteredView {
    scope: Scope,
    query: String,
    filters: Filters,
    scope_total: usize,
}

/// What the list area shows: the table, the empty result of a search or
/// filters, or the empty scope. A leaving pane keeps what it showed.
#[derive(Clone, PartialEq)]
enum Pane {
    List(Vec<TaskGroupData>),
    Filtered(FilteredView),
    Empty(Scope),
}

fn pane_of(groups: Vec<TaskGroupData>, filtered: FilteredView) -> Pane {
    if !groups.is_empty() {
        return Pane::List(groups);
    }
    let is_filtered = is_filtering(&filtered.query, &filtered.filters);
    if is_filtered {
        return Pane::Filtered(filtered);
    }
    Pane::Empty(filtered.scope)
}

fn pane_key_of(pane: &Pane) -> &'static str {
    match pane {
        Pane::List(_) => "list",
        Pane::Filtered(_) => "filtered",
        Pane::Empty(_) => "empty",
    }
}

fn pane_role_of(is_list: bool) -> Option<&'static str> {
    is_list.then_some("table")
}

fn pane_label_of(is_list: bool) -> Option<&'static str> {
    is_list.then_some("Tasks")
}

fn pane_class_of(is_list: bool) -> Option<&'static str> {
    is_list.then_some("pb-6")
}

fn header_meta_of(tasks: &[Task]) -> String {
    let total = count_label(tasks.len(), "task", "tasks");
    let tracked = tasks.iter().filter(|task| task.tracked_by_id.is_some());
    let tracked_count = tracked.count();
    if tracked_count == 0 {
        return total;
    }
    format!("{total} · {tracked_count} tracked now")
}

fn matches_task(task: &Task, query: &str, filters: &Filters) -> bool {
    let is_found = matches_search(task, query);
    is_found && matches_filters(task, filters)
}

fn matching_of(tasks: &[Task], query: &str, filters: &Filters) -> Vec<Task> {
    let matching = tasks
        .iter()
        .filter(|task| matches_task(task, query, filters));
    matching.cloned().collect()
}

fn in_scope_of(tasks: &[Task], scope: Scope) -> Vec<Task> {
    let kept = tasks.iter().filter(|task| is_in_scope(task.status, scope));
    kept.cloned().collect()
}

fn visible_groups_of(
    matching: &[Task],
    scope: Scope,
    placement: DelayedPlacement,
    draft_status: Option<StatusId>,
) -> Vec<TaskGroupData> {
    let placement_of = move |task: &Task| placement.placement_of(task);
    let visible = matching
        .iter()
        .filter(|task| is_in_scope(placement_of(task), scope));
    let visible_tasks: Vec<Task> = visible.cloned().collect();
    groups_of(&visible_tasks, scope, placement_of, draft_status)
}

fn status_in(tasks: &[Task], number: u32) -> Option<StatusId> {
    let mut candidates = tasks.iter();
    let found = candidates.find(|task| task.number == number);
    found.map(|task| task.status)
}

fn new_task_of(number: u32, status: StatusId, title: String) -> Task {
    Task {
        number,
        title,
        kind: IssueTypeId::Task,
        status,
        priority: PriorityId::None,
        label_ids: Vec::new(),
        assignee_ids: Vec::new(),
        due: None,
        sub_tasks: None,
        tracked_by_id: None,
    }
}

fn group_status_of(group: &TaskGroupData) -> StatusId {
    group.status
}

/// The groups of the table, which fade in and out as statuses gain or
/// lose their last task.
#[component]
fn TaskGroups(
    groups: Vec<TaskGroupData>,
    collapsed: Vec<StatusId>,
    draft_status: Option<StatusId>,
    on_toggle_collapsed: EventHandler<StatusId>,
    on_start_draft: EventHandler<StatusId>,
    on_create: EventHandler<(StatusId, String)>,
    on_cancel_draft: EventHandler<()>,
    handlers: TaskRowHandlers,
) -> Element {
    let list = use_presence_list(&groups, group_status_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        for row in rows {
            TaskGroup {
                key: "{row.key.value()}",
                status: row.key,
                presence: row.presence,
                tasks: row.item.tasks,
                is_collapsed: collapsed.contains(&row.key),
                is_drafting: draft_status == Some(row.key),
                on_toggle_collapsed,
                on_start_draft,
                on_create,
                on_cancel_draft,
                handlers,
            }
        }
    }
}

/// One pane of the list area, fading in or out.
#[component]
fn PaneRow(is_list: bool, presence: PresenceRow, children: Element) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            role: pane_role_of(is_list),
            aria_label: pane_label_of(is_list),
            class: pane_class_of(is_list),
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// A team's tasks grouped by status, with scope tabs, search and filters;
/// each row changes its priority, status and people from small menus, and a
/// task whose status changes waits a moment before it moves to its group.
#[component]
pub fn TaskLists01() -> Element {
    let mut tasks = use_signal(first_tasks);
    let mut scope = use_signal(|| Scope::Active);
    let mut query = use_signal(String::new);
    let mut filters = use_signal(Filters::default);
    let mut collapsed = use_signal(Vec::<StatusId>::new);
    let mut draft_status = use_signal(|| None::<StatusId>);
    let placement = use_delayed_placement();

    let current_scope = scope();
    let current_query = query();
    let current_filters = filters();
    let current_collapsed = collapsed();
    let current_draft = draft_status();
    let all_tasks = tasks();
    let matching = matching_of(&all_tasks, &current_query, &current_filters);
    let scope_counts = scope_counts_of(&matching);
    let all_scope_counts = scope_counts_of(&all_tasks);
    let scope_tasks = in_scope_of(&all_tasks, current_scope);
    let groups = visible_groups_of(&matching, current_scope, placement, current_draft);
    let header_meta = header_meta_of(&all_tasks);
    let filtered = FilteredView {
        scope: current_scope,
        query: current_query.clone(),
        filters: current_filters.clone(),
        scope_total: all_scope_counts.of(current_scope),
    };
    let pane = pane_of(groups, filtered);
    let panes = use_swap(&pane, pane_key_of);
    let pane_rows = panes.rows();

    let change_status = EventHandler::new(move |(number, status): (u32, StatusId)| {
        let previous = status_in(&tasks.peek(), number);
        let Some(previous) = previous else {
            return;
        };
        if previous == status {
            return;
        }
        placement.hold(number, previous);
        let change = move |task: &mut Task| task.status = status;
        tasks.with_mut(|current| *current = patched_tasks(current, number, change));
    });
    let change_priority = EventHandler::new(move |(number, priority): (u32, PriorityId)| {
        let change = move |task: &mut Task| task.priority = priority;
        tasks.with_mut(|current| *current = patched_tasks(current, number, change));
    });
    let change_assignees =
        EventHandler::new(move |(number, assignee_ids): (u32, Vec<&'static str>)| {
            let change = move |task: &mut Task| task.assignee_ids = assignee_ids.clone();
            tasks.with_mut(|current| *current = patched_tasks(current, number, change));
        });
    let handlers = TaskRowHandlers {
        on_status_change: change_status,
        on_priority_change: change_priority,
        on_assignees_change: change_assignees,
    };
    let toggle_collapsed = EventHandler::new(move |status: StatusId| {
        let is_collapsed = collapsed.peek().contains(&status);
        collapsed.with_mut(|current| *current = toggled_ids(current, status, !is_collapsed));
    });
    let start_draft = EventHandler::new(move |status: StatusId| {
        let shown_scope = *scope.peek();
        let is_hidden_by_scope = !is_in_scope(status, shown_scope);
        if is_hidden_by_scope {
            scope.set(Scope::Active);
        }
        collapsed.with_mut(|current| current.retain(|item| *item != status));
        draft_status.set(Some(status));
    });
    let create_task = EventHandler::new(move |(status, title): (StatusId, String)| {
        let number = next_task_number_of(&tasks.peek());
        let task = new_task_of(number, status, title);
        tasks.with_mut(|current| current.insert(0, task));
        draft_status.set(None);
    });
    let cancel_draft = EventHandler::new(move |()| draft_status.set(None));
    let toggle_filter = move |(key, value, is_included): (FilterKey, &'static str, bool)| {
        filters.with_mut(|current| *current = toggled_filters(current, key, value, is_included));
    };
    let clear_filters = EventHandler::new(move |()| {
        query.set(String::new());
        filters.set(Filters::default());
    });
    let new_task = EventHandler::new(move |()| start_draft.call(NEW_TASK_STATUS));
    let show_active = EventHandler::new(move |()| scope.set(Scope::Active));

    let pane_view = move |pane: Pane| -> Element {
        match pane {
            Pane::List(shown_groups) => rsx! {
                ColumnLabels {}
                TaskGroups {
                    groups: shown_groups,
                    collapsed: current_collapsed.clone(),
                    draft_status: current_draft,
                    on_toggle_collapsed: toggle_collapsed,
                    on_start_draft: start_draft,
                    on_create: create_task,
                    on_cancel_draft: cancel_draft,
                    handlers,
                }
            },
            Pane::Filtered(view) => rsx! {
                FilteredEmpty {
                    scope: view.scope,
                    query: view.query,
                    filters: view.filters,
                    scope_total: view.scope_total,
                    on_clear: clear_filters,
                }
            },
            Pane::Empty(shown_scope) => rsx! {
                ScopeEmpty {
                    scope: shown_scope,
                    on_new_task: new_task,
                    on_show_active: show_active,
                }
            },
        }
    };
    rsx! {
        div { class: "bg-background text-foreground @container flex h-svh min-h-[28rem] flex-col",
            header { class: "flex flex-col gap-3 px-3 pt-4 pb-3 sm:px-5",
                div { class: "flex items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h1 { class: "truncate text-sm font-semibold", "Tasks" }
                        p { class: "text-muted-foreground text-xs", "{header_meta}" }
                    }
                    Button { onclick: move |_| new_task.call(()),
                        PlusIcon {}
                        "New task"
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    ScopeSwitch {
                        scope: current_scope,
                        counts: scope_counts,
                        on_change: move |next: Scope| scope.set(next),
                    }
                    div { class: "flex w-full items-center gap-2 @xl:ml-auto @xl:w-auto",
                        SearchField {
                            value: current_query,
                            on_change: move |text: String| query.set(text),
                            placeholder: "Search tasks",
                            class: "min-w-0 flex-1 @xl:w-56 @xl:flex-none",
                        }
                        FilterMenu {
                            tasks: scope_tasks,
                            filters: current_filters,
                            on_toggle: toggle_filter,
                            on_clear: clear_filters,
                        }
                    }
                }
            }
            div { class: "relative min-h-0 flex-1 overflow-y-auto",
                for row in pane_rows {
                    PaneRow {
                        key: "{row.key}",
                        is_list: row.key == "list",
                        presence: row.presence,
                        {pane_view(row.item)}
                    }
                }
            }
        }
    }
}
