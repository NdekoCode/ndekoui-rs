pub mod column_labels;
pub mod data;
pub mod draft_row;
pub mod empty_list;
pub mod filter_menu;
pub mod motion_parts;
pub mod property_menus;
pub mod scope_switch;
pub mod search_field;
pub mod selection_bar;
pub mod task_glyphs;
pub mod task_grid;
pub mod task_group;
pub mod task_model;
pub mod task_row;
pub mod use_delayed_placement;

use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};

use crate::components::ui::button::Button;

use self::column_labels::{ColumnLabels, SelectionState};
use self::data::{IssueTypeId, PriorityId, StatusId, Task, first_tasks};
use self::empty_list::{FilteredEmpty, ScopeEmpty};
use self::filter_menu::FilterMenu;
use self::motion_parts::{fade_presence, follow_or_hold};
use self::scope_switch::ScopeSwitch;
use self::search_field::SearchField;
use self::selection_bar::SelectionBar;
use self::task_group::TaskGroup;
use self::task_model::{
    FilterKey, Filters, Scope, TaskGroupData, count_label, groups_of, is_filtering, is_in_scope,
    matches_filters, matches_search, next_task_number_of, range_between, scope_counts_of,
    toggled_filters, toggled_ids, with_range,
};
use self::task_row::TaskRowHandlers;
use self::use_delayed_placement::{DelayedPlacement, use_delayed_placement};

const NEW_TASK_STATUS: StatusId = StatusId::Todo;

const IGNORED_ESCAPE_TARGETS: &str =
    r#"input, textarea, select, [contenteditable="true"], [role="menu"]"#;

/// What the list area shows: the table, the empty result of a search or
/// filters, or the empty scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Pane {
    List,
    Filtered,
    Empty,
}

fn pane_of(has_groups: bool, is_filtered: bool) -> Pane {
    if has_groups {
        return Pane::List;
    }
    if is_filtered {
        return Pane::Filtered;
    }
    Pane::Empty
}

fn pane_key_of(pane: &Pane) -> Pane {
    *pane
}

fn pane_role_of(pane: Pane) -> Option<&'static str> {
    let is_list = pane == Pane::List;
    is_list.then_some("table")
}

fn pane_label_of(pane: Pane) -> Option<&'static str> {
    let is_list = pane == Pane::List;
    is_list.then_some("Tasks")
}

fn pane_class_of(pane: Pane) -> Option<&'static str> {
    let is_list = pane == Pane::List;
    is_list.then_some("pb-24")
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

/// Whether an Escape belongs to something else: a field, an open menu, or
/// a handler that took it already.
fn is_ignored_escape(event: &ev::KeyboardEvent) -> bool {
    if event.default_prevented() {
        return true;
    }
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<HtmlElement>() else {
        return false;
    };
    let closest = element.closest(IGNORED_ESCAPE_TARGETS);
    let found = closest.ok().flatten();
    found.is_some()
}

/// The numbers of the tasks shown in the open groups, in the order they
/// show.
fn shown_ids_of(groups: &[TaskGroupData], collapsed: &[StatusId]) -> Vec<u32> {
    let open_groups = groups
        .iter()
        .filter(|group| !collapsed.contains(&group.status));
    let shown_tasks = open_groups.flat_map(|group| group.tasks.iter());
    let numbers = shown_tasks.map(|task| task.number);
    numbers.collect()
}

fn shown_selected_of(selected: &[u32], shown: &[u32]) -> Vec<u32> {
    let kept = selected.iter().filter(|number| shown.contains(number));
    kept.copied().collect()
}

fn selected_tasks_of(tasks: &[Task], shown_selected: &[u32]) -> Vec<Task> {
    let kept = tasks
        .iter()
        .filter(|task| shown_selected.contains(&task.number));
    kept.cloned().collect()
}

fn selection_state_of(selected_count: usize, shown_count: usize) -> SelectionState {
    if selected_count == 0 {
        return SelectionState::None;
    }
    if selected_count == shown_count {
        return SelectionState::All;
    }
    SelectionState::Some
}

/// A change made on a selected row reaches every selected task; one made
/// on another row reaches only that task.
fn targets_of(shown_selected: &[u32], number: u32) -> Vec<u32> {
    let is_in_selection = shown_selected.contains(&number);
    if is_in_selection {
        return shown_selected.to_vec();
    }
    vec![number]
}

/// The tasks with the ones of `numbers` changed.
fn patched_where(tasks: &[Task], numbers: &[u32], change: impl Fn(&mut Task)) -> Vec<Task> {
    let mut next = tasks.to_vec();
    let targets = next
        .iter_mut()
        .filter(|task| numbers.contains(&task.number));
    for task in targets {
        change(task);
    }
    next
}

/// The tasks of `numbers` whose status is not `status` yet, with the
/// status they leave.
fn moving_of(tasks: &[Task], numbers: &[u32], status: StatusId) -> Vec<(u32, StatusId)> {
    let targets = tasks.iter().filter(|task| numbers.contains(&task.number));
    let moving = targets.filter(|task| task.status != status);
    let leaving = moving.map(|task| (task.number, task.status));
    leaving.collect()
}

fn assignees_in(tasks: &[Task], number: u32) -> Option<Vec<&'static str>> {
    let mut candidates = tasks.iter();
    let found = candidates.find(|task| task.number == number);
    found.map(|task| task.assignee_ids.clone())
}

/// The ids of `ids` that `others` does not hold.
fn missing_from(ids: &[&'static str], others: &[&'static str]) -> Vec<&'static str> {
    let missing = ids.iter().filter(|id| !others.contains(id));
    missing.copied().collect()
}

/// Applies one row's change of people to a task: the people taken off
/// leave it, the people added join it.
fn assign_after(target: &mut Task, added: &[&'static str], removed: &[&'static str]) {
    let kept = missing_from(&target.assignee_ids, removed);
    let joining = missing_from(added, &kept);
    let mut next = kept;
    next.extend(joining);
    target.assignee_ids = next;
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

fn group_tasks_of(groups: &[TaskGroupData], status: StatusId) -> Option<Vec<Task>> {
    let mut candidates = groups.iter();
    let found = candidates.find(|group| group.status == status);
    found.map(|group| group.tasks.clone())
}

/// A group's tasks as the list has them now, or as they last were once
/// the group leaves.
fn use_group_tasks(groups: Signal<Vec<TaskGroupData>>, status: StatusId) -> Signal<Vec<Task>> {
    let kept = Memo::new(move |previous: Option<&Vec<Task>>| {
        let found = groups.with(|all| group_tasks_of(all, status));
        let last = previous.cloned().unwrap_or_default();
        found.unwrap_or(last)
    });
    kept.into()
}

fn is_collapsed_of(collapsed: Signal<Vec<StatusId>>, status: StatusId) -> Signal<bool> {
    Signal::derive(move || collapsed.with(|all| all.contains(&status)))
}

fn is_drafting_of(draft_status: Signal<Option<StatusId>>, status: StatusId) -> Signal<bool> {
    Signal::derive(move || draft_status.get() == Some(status))
}

/// The groups of the table, which fade in and out as statuses gain or
/// lose their last task.
#[component]
fn TaskGroups(
    #[prop(into)] groups: Signal<Vec<TaskGroupData>>,
    #[prop(into)] selected_ids: Signal<Vec<u32>>,
    #[prop(into)] collapsed: Signal<Vec<StatusId>>,
    #[prop(into)] draft_status: Signal<Option<StatusId>>,
    on_toggle_collapsed: Callback<StatusId>,
    on_start_draft: Callback<StatusId>,
    on_create: Callback<(StatusId, String)>,
    on_cancel_draft: Callback<()>,
    handlers: TaskRowHandlers,
) -> impl IntoView {
    let rows = use_presence_list(groups, group_status_of, PresenceMode::Sync);
    view! {
        <For each=move || rows.rows() key=|row| row.key let:row>
            <TaskGroup
                status=row.key
                presence=row.presence
                tasks=use_group_tasks(groups, row.key)
                selected_ids=selected_ids
                is_collapsed=is_collapsed_of(collapsed, row.key)
                is_drafting=is_drafting_of(draft_status, row.key)
                on_toggle_collapsed=on_toggle_collapsed
                on_start_draft=on_start_draft
                on_create=on_create
                on_cancel_draft=on_cancel_draft
                handlers=handlers
            />
        </For>
    }
}

/// One pane of the list area, fading in or out. A leaving pane holds what
/// it showed, as React's leaving child keeps its last props.
#[component]
fn PaneRow(
    pane: Pane,
    current: Signal<Pane>,
    presence: PresenceRow,
    children: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    // Runs as soon as the pane changes, before the content's own effects.
    ImmediateEffect::new_scoped(move || {
        let is_current = current.with(|shown| *shown == pane);
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| children());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <div
            role=pane_role_of(pane)
            aria-label=pane_label_of(pane)
            class=pane_class_of(pane)
            style=move || presence.style()
            node_ref=presence.node()
        >
            {drawn}
        </div>
    }
}

/// A team's tasks grouped by status, with scope tabs, search and filters.
/// Rows are picked with their boxes (Shift picks a run of them), and a
/// floating bar changes the status, priority or people of every picked
/// task at once; a change made on a picked row reaches them all too.
#[component]
pub fn TaskLists02() -> impl IntoView {
    let tasks = RwSignal::new(first_tasks());
    let scope = RwSignal::new(Scope::Active);
    let query = RwSignal::new(String::new());
    let filters = RwSignal::new(Filters::default());
    let collapsed = RwSignal::new(Vec::<StatusId>::new());
    let draft_status = RwSignal::new(None::<StatusId>);
    let selected_ids = RwSignal::new(Vec::<u32>::new());
    let anchor_id = RwSignal::new(None::<u32>);
    let placement = use_delayed_placement();

    let matching_tasks = Memo::new(move |_| {
        let current_query = query.get();
        let current_filters = filters.get();
        tasks.with(|all| matching_of(all, &current_query, &current_filters))
    });
    let scope_counts =
        Memo::new(move |_| matching_tasks.with(|matching| scope_counts_of(matching)));
    let all_scope_counts = Memo::new(move |_| tasks.with(|all| scope_counts_of(all)));
    let scope_tasks = Memo::new(move |_| {
        let current = scope.get();
        tasks.with(|all| in_scope_of(all, current))
    });
    let groups = Memo::new(move |_| {
        let current_scope = scope.get();
        let current_draft = draft_status.get();
        matching_tasks
            .with(|matching| visible_groups_of(matching, current_scope, placement, current_draft))
    });
    let shown_ids = Memo::new(move |_| {
        let current_collapsed = collapsed.get();
        groups.with(|all| shown_ids_of(all, &current_collapsed))
    });
    let shown_selected = Memo::new(move |_| {
        let shown = shown_ids.get();
        selected_ids.with(|selected| shown_selected_of(selected, &shown))
    });
    let selected_tasks = Memo::new(move |_| {
        let selected = shown_selected.get();
        tasks.with(|all| selected_tasks_of(all, &selected))
    });
    let has_selection =
        Signal::derive(move || shown_selected.with(|selected| !selected.is_empty()));
    let selection = Signal::derive(move || {
        let selected_count = shown_selected.with(Vec::len);
        let shown_count = shown_ids.with(Vec::len);
        selection_state_of(selected_count, shown_count)
    });
    let shown_pane = Signal::derive(move || {
        let has_groups = groups.with(|all| !all.is_empty());
        let current_query = query.get();
        let is_filtered = filters.with(|current| is_filtering(&current_query, current));
        pane_of(has_groups, is_filtered)
    });
    let scope_total = Signal::derive(move || {
        let current = scope.get();
        let counts = all_scope_counts.get();
        counts.of(current)
    });
    let header_meta = move || tasks.with(|all| header_meta_of(all));

    // Escape clears the selection while there is one, unless a field or a
    // menu takes it.
    Effect::new(move |_| {
        if !has_selection.get() {
            return;
        }
        let listener = window_event_listener(ev::keydown, move |event| {
            if event.key() != "Escape" {
                return;
            }
            if is_ignored_escape(&event) {
                return;
            }
            selected_ids.set(Vec::new());
        });
        on_cleanup(move || listener.remove());
    });

    let apply_status = move |numbers: Vec<u32>, status: StatusId| {
        let moving = tasks.with_untracked(|all| moving_of(all, &numbers, status));
        for (number, previous) in moving {
            placement.hold(number, previous);
        }
        let change = move |task: &mut Task| task.status = status;
        tasks.update(|current| *current = patched_where(current, &numbers, change));
    };
    let apply_priority = move |numbers: Vec<u32>, priority: PriorityId| {
        let change = move |task: &mut Task| task.priority = priority;
        tasks.update(|current| *current = patched_where(current, &numbers, change));
    };
    let targets_from =
        move |number: u32| shown_selected.with_untracked(|selected| targets_of(selected, number));
    let change_status = Callback::new(move |(number, status): (u32, StatusId)| {
        apply_status(targets_from(number), status);
    });
    let change_priority = Callback::new(move |(number, priority): (u32, PriorityId)| {
        apply_priority(targets_from(number), priority);
    });
    let change_assignees =
        Callback::new(move |(number, assignee_ids): (u32, Vec<&'static str>)| {
            let previous = tasks.with_untracked(|all| assignees_in(all, number));
            let Some(previous) = previous else {
                return;
            };
            let added = missing_from(&assignee_ids, &previous);
            let removed = missing_from(&previous, &assignee_ids);
            let numbers = targets_from(number);
            let change = move |target: &mut Task| assign_after(target, &added, &removed);
            tasks.update(|current| *current = patched_where(current, &numbers, change));
        });
    let select = Callback::new(move |(number, is_selected, is_range): (u32, bool, bool)| {
        let current = shown_selected.get_untracked();
        let anchor = anchor_id.get_untracked();
        let range_anchor = anchor.filter(|_| is_range);
        if let Some(anchor) = range_anchor {
            let range = shown_ids.with_untracked(|shown| range_between(shown, anchor, number));
            selected_ids.set(with_range(&current, &range, is_selected));
            return;
        }
        selected_ids.set(toggled_ids(&current, number, is_selected));
        anchor_id.set(Some(number));
    });
    let handlers = TaskRowHandlers {
        on_status_change: change_status,
        on_priority_change: change_priority,
        on_assignees_change: change_assignees,
        on_select: select,
    };
    let toggle_all = Callback::new(move |is_selected: bool| {
        if is_selected {
            selected_ids.set(shown_ids.get_untracked());
            return;
        }
        selected_ids.set(Vec::new());
    });
    let bar_status = Callback::new(move |status: StatusId| {
        apply_status(shown_selected.get_untracked(), status);
    });
    let bar_priority = Callback::new(move |priority: PriorityId| {
        apply_priority(shown_selected.get_untracked(), priority);
    });
    let bar_assignee = Callback::new(move |(person_id, is_included): (&'static str, bool)| {
        let numbers = shown_selected.get_untracked();
        let change = move |task: &mut Task| {
            task.assignee_ids = toggled_ids(&task.assignee_ids, person_id, is_included);
        };
        tasks.update(|current| *current = patched_where(current, &numbers, change));
    });
    let clear_selection = Callback::new(move |()| selected_ids.set(Vec::new()));
    let toggle_collapsed = Callback::new(move |status: StatusId| {
        let is_collapsed = collapsed.with_untracked(|current| current.contains(&status));
        collapsed.update(|current| *current = toggled_ids(current, status, !is_collapsed));
    });
    let start_draft = Callback::new(move |status: StatusId| {
        let current_scope = scope.get_untracked();
        let is_hidden_by_scope = !is_in_scope(status, current_scope);
        if is_hidden_by_scope {
            scope.set(Scope::Active);
        }
        collapsed.update(|current| current.retain(|item| *item != status));
        draft_status.set(Some(status));
    });
    let create_task = Callback::new(move |(status, title): (StatusId, String)| {
        let number = tasks.with_untracked(|all| next_task_number_of(all));
        let task = new_task_of(number, status, title);
        tasks.update(|current| current.insert(0, task));
        draft_status.set(None);
    });
    let cancel_draft = Callback::new(move |()| draft_status.set(None));
    let toggle_filter = Callback::new(
        move |(key, value, is_included): (FilterKey, &'static str, bool)| {
            filters.update(|current| *current = toggled_filters(current, key, value, is_included));
        },
    );
    let clear_filters = Callback::new(move |()| {
        query.set(String::new());
        filters.set(Filters::default());
    });
    let new_task = Callback::new(move |()| start_draft.run(NEW_TASK_STATUS));
    let show_active = Callback::new(move |()| scope.set(Scope::Active));
    let set_scope = Callback::new(move |next: Scope| scope.set(next));
    let set_query = Callback::new(move |text: String| query.set(text));

    let panes = use_swap(shown_pane, pane_key_of);
    let pane_view = move |pane: Pane| -> AnyView {
        match pane {
            Pane::List => view! {
                <ColumnLabels selection=selection on_toggle_all=toggle_all />
                <TaskGroups
                    groups=groups
                    selected_ids=shown_selected
                    collapsed=collapsed
                    draft_status=draft_status
                    on_toggle_collapsed=toggle_collapsed
                    on_start_draft=start_draft
                    on_create=create_task
                    on_cancel_draft=cancel_draft
                    handlers=handlers
                />
            }
            .into_any(),
            Pane::Filtered => view! {
                <FilteredEmpty
                    scope=scope
                    query=query
                    filters=filters
                    scope_total=scope_total
                    on_clear=clear_filters
                />
            }
            .into_any(),
            Pane::Empty => view! {
                <ScopeEmpty scope=scope on_new_task=new_task on_show_active=show_active />
            }
            .into_any(),
        }
    };
    view! {
        <div class="bg-background text-foreground @container flex h-svh min-h-[28rem] flex-col">
            <header class="flex flex-col gap-3 px-3 pt-4 pb-3 sm:px-5">
                <div class="flex items-center justify-between gap-3">
                    <div class="min-w-0">
                        <h1 class="truncate text-sm font-semibold">"Tasks"</h1>
                        <p class="text-muted-foreground text-xs">{header_meta}</p>
                    </div>
                    <Button on_click=move |_| new_task.run(())>
                        <PlusIcon />
                        "New task"
                    </Button>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <ScopeSwitch scope=scope counts=scope_counts on_change=set_scope />
                    <div class="flex w-full items-center gap-2 @xl:ml-auto @xl:w-auto">
                        <SearchField
                            value=query
                            on_change=set_query
                            placeholder="Search tasks"
                            class="min-w-0 flex-1 @xl:w-56 @xl:flex-none"
                        />
                        <FilterMenu
                            tasks=scope_tasks
                            filters=filters
                            on_toggle=toggle_filter
                            on_clear=clear_filters
                        />
                    </div>
                </div>
            </header>
            <div class="relative min-h-0 flex-1">
                <div class="absolute inset-0 overflow-y-auto">
                    <For each=move || panes.rows() key=|row| row.key let:row>
                        <PaneRow pane=row.key current=shown_pane presence=row.presence>
                            {pane_view(row.key)}
                        </PaneRow>
                    </For>
                </div>
                <div class="pointer-events-none absolute inset-x-0 bottom-4 flex justify-center px-3">
                    <SelectionBar
                        tasks=selected_tasks
                        on_status=bar_status
                        on_priority=bar_priority
                        on_assignee=bar_assignee
                        on_clear=clear_selection
                    />
                </div>
            </div>
        </div>
    }
    .into_any()
}
