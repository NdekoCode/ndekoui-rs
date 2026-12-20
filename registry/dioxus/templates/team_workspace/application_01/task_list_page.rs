use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};

use crate::components::ui::button::Button;

use super::column_labels::ColumnLabels;
use super::data::{PriorityId, StatusId, Task};
use super::empty_list::{FilteredEmpty, ScopeEmpty};
use super::filter_menu::FilterMenu;
use super::motion_parts::fade_presence;
use super::scope_switch::ScopeSwitch;
use super::search_field::SearchField;
use super::task_edits::TaskPatch;
use super::task_group::TaskGroup;
use super::task_model::{
    FilterKey, Filters, Scope, TaskGroupData, count_label, groups_of, is_filtering, is_in_scope,
    matches_filters, matches_search, scope_counts_of, toggled_filters, toggled_ids,
};
use super::task_row::TaskRowHandlers;
use super::use_delayed_placement::{DelayedPlacement, use_delayed_placement};

/// The status a new task starts in.
pub const NEW_TASK_STATUS: StatusId = StatusId::Todo;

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
    is_list.then_some("My tasks")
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

/// The task numbers in the order the groups show them, for the drawer's
/// previous and next.
fn sequence_of(groups: &[TaskGroupData]) -> Vec<u32> {
    let mut numbers = Vec::new();
    for group in groups {
        let group_numbers = group.tasks.iter().map(|task| task.number);
        numbers.extend(group_numbers);
    }
    numbers
}

fn matches_query_and_filters(task: &Task, query: &str, filters: &Filters) -> bool {
    let is_search_match = matches_search(task, query);
    let is_filter_match = matches_filters(task, filters);
    is_search_match && is_filter_match
}

fn matching_of(tasks: &[Task], query: &str, filters: &Filters) -> Vec<Task> {
    let matching = tasks
        .iter()
        .filter(|task| matches_query_and_filters(task, query, filters));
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

fn group_status_of(group: &TaskGroupData) -> StatusId {
    group.status
}

/// The groups of the table, which fade in and out as statuses gain or
/// lose their last task.
#[component]
fn TaskGroups(
    groups: Vec<TaskGroupData>,
    open_task_id: Option<u32>,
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
                open_task_id,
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

/// The signed-in person's tasks grouped by status, with scope tabs, search
/// and filters. A row changes its priority, status and people in place, a
/// task whose status changes waits a moment before it moves, and a title
/// opens the task with the list's order for previous and next.
#[component]
pub fn TaskListPage(
    tasks: Vec<Task>,
    open_task_id: Option<u32>,
    draft_status: Option<StatusId>,
    on_draft_status_change: EventHandler<Option<StatusId>>,
    on_open_task: EventHandler<(u32, Vec<u32>)>,
    on_patch_task: EventHandler<(u32, TaskPatch)>,
    on_create_task: EventHandler<(StatusId, String)>,
) -> Element {
    let mut scope = use_signal(|| Scope::Active);
    let mut query = use_signal(String::new);
    let mut filters = use_signal(Filters::default);
    let mut collapsed = use_signal(Vec::<StatusId>::new);
    let placement = use_delayed_placement();

    // React corrects these while it renders: an open draft always shows,
    // in the active scope and in an unfolded group.
    use_effect(use_reactive!(|draft_status| {
        let Some(status) = draft_status else {
            return;
        };
        let current_scope = scope();
        let is_hidden_by_scope = !is_in_scope(status, current_scope);
        if is_hidden_by_scope {
            scope.set(Scope::Active);
        }
        let is_collapsed = collapsed.read().contains(&status);
        if is_collapsed {
            collapsed.with_mut(|current| *current = toggled_ids(current, status, false));
        }
    }));

    let current_scope = scope();
    let current_query = query();
    let current_filters = filters();
    let current_collapsed = collapsed();
    let matching = matching_of(&tasks, &current_query, &current_filters);
    let scope_counts = scope_counts_of(&matching);
    let all_scope_counts = scope_counts_of(&tasks);
    let scope_tasks = in_scope_of(&tasks, current_scope);
    let groups = visible_groups_of(&matching, current_scope, placement, draft_status);
    let sequence = sequence_of(&groups);
    let header_meta = header_meta_of(&tasks);
    let filtered = FilteredView {
        scope: current_scope,
        query: current_query.clone(),
        filters: current_filters.clone(),
        scope_total: all_scope_counts.of(current_scope),
    };
    let pane = pane_of(groups, filtered);
    let panes = use_swap(&pane, pane_key_of);
    let pane_rows = panes.rows();

    let known_tasks = tasks.clone();
    let change_status = EventHandler::new(move |(number, status): (u32, StatusId)| {
        let previous = status_in(&known_tasks, number);
        let Some(previous) = previous else {
            return;
        };
        if previous == status {
            return;
        }
        placement.hold(number, previous);
        on_patch_task.call((number, TaskPatch::Status(status)));
    });
    let change_priority = EventHandler::new(move |(number, priority): (u32, PriorityId)| {
        on_patch_task.call((number, TaskPatch::Priority(priority)));
    });
    let change_assignees =
        EventHandler::new(move |(number, assignee_ids): (u32, Vec<&'static str>)| {
            on_patch_task.call((number, TaskPatch::Assignees(assignee_ids)));
        });
    let open_task = EventHandler::new(move |number: u32| {
        on_open_task.call((number, sequence.clone()));
    });
    let handlers = TaskRowHandlers {
        on_status_change: change_status,
        on_priority_change: change_priority,
        on_assignees_change: change_assignees,
        on_open: open_task,
    };
    let toggle_collapsed = EventHandler::new(move |status: StatusId| {
        let is_collapsed = collapsed.peek().contains(&status);
        collapsed.with_mut(|current| *current = toggled_ids(current, status, !is_collapsed));
    });
    let start_draft = EventHandler::new(move |status: StatusId| {
        on_draft_status_change.call(Some(status));
    });
    let cancel_draft = EventHandler::new(move |()| on_draft_status_change.call(None));
    let create_task = EventHandler::new(move |(status, title): (StatusId, String)| {
        on_create_task.call((status, title));
        on_draft_status_change.call(None);
    });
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
                    open_task_id,
                    collapsed: current_collapsed.clone(),
                    draft_status,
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
        div { class: "@container flex min-h-0 flex-1 flex-col",
            header { class: "flex flex-col gap-3 px-3 pt-4 pb-3 sm:px-5",
                div { class: "flex items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h1 { class: "truncate text-sm font-semibold", "My tasks" }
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
                            placeholder: "Search my tasks",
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
