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

use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

use crate::components::ui::button::Button;

use self::column_labels::{ColumnLabels, SelectionState};
use self::data::{IssueTypeId, PriorityId, StatusId, Task, first_tasks};
use self::empty_list::{FilteredEmpty, ScopeEmpty};
use self::filter_menu::FilterMenu;
use self::motion_parts::fade_presence;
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

#[derive(Clone, PartialEq)]
struct FilteredView {
    scope: Scope,
    query: String,
    filters: Filters,
    scope_total: usize,
}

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

fn pane_look_of(is_list: bool) -> Option<Look> {
    is_list.then(|| Look::new().pb_24())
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

fn targets_of(shown_selected: &[u32], number: u32) -> Vec<u32> {
    let is_in_selection = shown_selected.contains(&number);
    if is_in_selection {
        return shown_selected.to_vec();
    }
    vec![number]
}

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

fn missing_from(ids: &[&'static str], others: &[&'static str]) -> Vec<&'static str> {
    let missing = ids.iter().filter(|id| !others.contains(id));
    missing.copied().collect()
}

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

fn follow_escape(
    script: CopyValue<Option<Script>>,
    has_selection: CopyValue<bool>,
    selected_ids: Signal<Vec<u32>>,
) {
    let running = follow_escape_script();
    script.set(Some(running));
    spawn(clear_on_escape(running, has_selection, selected_ids));
}

async fn clear_on_escape(
    script: Script,
    has_selection: CopyValue<bool>,
    selected_ids: Signal<Vec<u32>>,
) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        if has_selection.cloned() {
            selected_ids.set(Vec::new());
        }
    }
}

fn stop_escape(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

fn group_status_of(group: &TaskGroupData) -> StatusId {
    group.status
}

struct TaskGroups {
    key: Key,
    groups: Vec<TaskGroupData>,
    selected_ids: Vec<u32>,
    collapsed: Vec<StatusId>,
    draft_status: Option<StatusId>,
    on_toggle_collapsed: EventHandler<StatusId>,
    on_start_draft: EventHandler<StatusId>,
    on_create: EventHandler<(StatusId, String)>,
    on_cancel_draft: EventHandler<()>,
    handlers: TaskRowHandlers,
}

roots!(TaskGroups);

impl TaskGroups {
    #[track_caller]
    pub fn new(
        groups: Vec<TaskGroupData>,
        selected_ids: Vec<u32>,
        collapsed: Vec<StatusId>,
        handlers: TaskRowHandlers,
    ) -> Self {
        Self {
            key: Key::here(),
            groups,
            selected_ids,
            collapsed,
            draft_status: None,
            on_toggle_collapsed: Callback::new(|_| {}),
            on_start_draft: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
            on_cancel_draft: Callback::new(|_| {}),
            handlers,
        }
    }

    pub fn draft_status(mut self, draft_status: StatusId) -> Self {
        self.draft_status = Some(draft_status);
        self
    }

    pub fn on_toggle_collapsed(mut self, on_toggle_collapsed: impl Fn(StatusId) + 'static) -> Self {
        self.on_toggle_collapsed = Callback::new(on_toggle_collapsed);
        self
    }

    pub fn on_start_draft(mut self, on_start_draft: impl Fn(StatusId) + 'static) -> Self {
        self.on_start_draft = Callback::new(on_start_draft);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn((StatusId, String)) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel_draft(mut self, on_cancel_draft: impl Fn(()) + 'static) -> Self {
        self.on_cancel_draft = Callback::new(on_cancel_draft);
        self
    }
}

impl RenderRoots for TaskGroups {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            groups,
            selected_ids,
            collapsed,
            draft_status,
            on_toggle_collapsed,
            on_start_draft,
            on_create,
            on_cancel_draft,
            handlers,
            ..
        } = self;

        let list = use_presence_list(window, cx, &groups, group_status_of, PresenceMode::Sync);
        let rows = list.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            TaskGroup::new(
                row.key,
                row.presence,
                row.item.tasks,
                selected_ids.clone(),
                handlers.clone(),
            )
            .key(row.key.value())
            .is_collapsed(collapsed.contains(&row.key))
            .is_drafting(draft_status == Some(row.key))
            .on_toggle_collapsed({
                let on_toggle_collapsed = on_toggle_collapsed.clone();
                move |event| on_toggle_collapsed.call(event)
            })
            .on_start_draft({
                let on_start_draft = on_start_draft.clone();
                move |event| on_start_draft.call(event)
            })
            .on_create({
                let on_create = on_create.clone();
                move |event| on_create.call(event)
            })
            .on_cancel_draft({
                let on_cancel_draft = on_cancel_draft.clone();
                move |event| on_cancel_draft.call(event)
            })
        }))
    }
}

struct PaneRow {
    key: Key,
    is_list: bool,
    presence: PresenceRow,
    children: Vec<AnyElement>,
}

component!(PaneRow);

impl PaneRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            is_list: false,
            presence,
            children: Vec::new(),
        }
    }

    pub fn is_list(mut self, is_list: bool) -> Self {
        self.is_list = is_list;
        self
    }
}

impl ParentElement for PaneRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PaneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_list,
            presence,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div()
            .look(cn([
                pane_look_of(is_list).unwrap_or_default(),
                presence.look(),
            ]))
            .when_some(
                pane_role_of(is_list).and_then(html::role_named),
                |parent, role| parent.role(role),
            )
            .when_some(pane_label_of(is_list), |parent, text| {
                parent.aria_label(text)
            })
            .children(children)
            .carried(presence)
    }
}

pub struct TaskLists02 {
    key: Key,
}

component!(TaskLists02);
ndekoui_gpui::default_new!(TaskLists02);

#[allow(dead_code)]
impl TaskLists02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskLists02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tasks = use_signal(window, cx, first_tasks);
        let scope = use_signal(window, cx, || Scope::Active);
        let query = use_signal(window, cx, String::new);
        let filters = use_signal(window, cx, Filters::default);
        let collapsed = use_signal(window, cx, Vec::<StatusId>::new);
        let draft_status = use_signal(window, cx, || None::<StatusId>);
        let selected_ids = use_signal(window, cx, Vec::<u32>::new);
        let anchor_id = use_signal(window, cx, || None::<u32>);
        let placement = use_delayed_placement(window, cx);
        let has_selection_now = use_hook(window, cx, || CopyValue::new(false));
        let escape_script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let escape_script = escape_script.clone();
            let has_selection_now = has_selection_now.clone();
            let selected_ids = selected_ids.clone();
            move || follow_escape(escape_script, has_selection_now, selected_ids)
        });
        use_drop(window, cx, move || stop_escape(escape_script));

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
        let shown_ids = shown_ids_of(&groups, &current_collapsed);
        let shown_selected = selected_ids.with(|selected| shown_selected_of(selected, &shown_ids));
        let selected_tasks = selected_tasks_of(&all_tasks, &shown_selected);
        let has_selection = !shown_selected.is_empty();
        has_selection_now.set(has_selection);
        let selection = selection_state_of(shown_selected.len(), shown_ids.len());
        let header_meta = header_meta_of(&all_tasks);
        let filtered = FilteredView {
            scope: current_scope,
            query: current_query.clone(),
            filters: current_filters.clone(),
            scope_total: all_scope_counts.of(current_scope),
        };
        let pane = pane_of(groups, filtered);
        let panes = use_swap(window, cx, &pane, pane_key_of);
        let pane_rows = panes.rows();

        let apply_status = {
            let tasks = tasks.clone();
            move |numbers: Vec<u32>, status: StatusId| {
                let moving = moving_of(&tasks.peek(), &numbers, status);
                for (number, previous) in moving {
                    placement.hold(number, previous);
                }
                let change = move |task: &mut Task| task.status = status;
                tasks.with_mut(|current| {
                    *current = patched_where(current, &numbers, change);
                });
            }
        };
        let apply_priority = {
            let tasks = tasks.clone();
            move |numbers: Vec<u32>, priority: PriorityId| {
                let change = move |task: &mut Task| task.priority = priority;
                tasks.with_mut(|current| {
                    *current = patched_where(current, &numbers, change);
                });
            }
        };
        let targets_from = {
            let selected_now = shown_selected.clone();
            move |number: u32| targets_of(&selected_now, number)
        };
        let status_targets = targets_from.clone();
        let change_status = EventHandler::new({
            let apply_status = apply_status.clone();
            move |(number, status): (u32, StatusId)| {
                apply_status(status_targets(number), status);
            }
        });
        let priority_targets = targets_from.clone();
        let change_priority = EventHandler::new({
            let apply_priority = apply_priority.clone();
            move |(number, priority): (u32, PriorityId)| {
                apply_priority(priority_targets(number), priority);
            }
        });
        let change_assignees = EventHandler::new({
            let tasks = tasks.clone();
            move |(number, assignee_ids): (u32, Vec<&'static str>)| {
                let previous = assignees_in(&tasks.peek(), number);
                let Some(previous) = previous else {
                    return;
                };
                let added = missing_from(&assignee_ids, &previous);
                let removed = missing_from(&previous, &assignee_ids);
                let numbers = targets_from(number);
                let change = move |target: &mut Task| assign_after(target, &added, &removed);
                tasks.with_mut(|current| {
                    *current = patched_where(current, &numbers, change);
                });
            }
        });
        let select_from = shown_selected.clone();
        let select_shown = shown_ids.clone();
        let select = EventHandler::new({
            let selected_ids = selected_ids.clone();
            move |(number, is_selected, is_range): (u32, bool, bool)| {
                let anchor = *anchor_id.peek();
                let range_anchor = anchor.filter(|_| is_range);
                if let Some(anchor) = range_anchor {
                    let range = range_between(&select_shown, anchor, number);
                    selected_ids.set(with_range(&select_from, &range, is_selected));
                    return;
                }
                selected_ids.set(toggled_ids(&select_from, number, is_selected));
                anchor_id.set(Some(number));
            }
        });
        let handlers = TaskRowHandlers {
            on_status_change: change_status,
            on_priority_change: change_priority,
            on_assignees_change: change_assignees,
            on_select: select,
        };
        let all_shown = shown_ids.clone();
        let toggle_all = EventHandler::new({
            let selected_ids = selected_ids.clone();
            move |is_selected: bool| {
                if is_selected {
                    selected_ids.set(all_shown.clone());
                    return;
                }
                selected_ids.set(Vec::new());
            }
        });
        let bar_status_targets = shown_selected.clone();
        let bar_status = move |status: StatusId| apply_status(bar_status_targets.clone(), status);
        let bar_priority_targets = shown_selected.clone();
        let bar_priority = move |priority: PriorityId| {
            apply_priority(bar_priority_targets.clone(), priority);
        };
        let bar_assignee_targets = shown_selected.clone();
        let bar_assignee = {
            let tasks = tasks.clone();
            move |(person_id, is_included): (&'static str, bool)| {
                let change = move |task: &mut Task| {
                    task.assignee_ids = toggled_ids(&task.assignee_ids, person_id, is_included);
                };
                let numbers = &bar_assignee_targets;
                tasks.with_mut(|current| {
                    *current = patched_where(current, numbers, change);
                });
            }
        };
        let clear_selection = move |()| selected_ids.set(Vec::new());
        let toggle_collapsed = EventHandler::new({
            let collapsed = collapsed.clone();
            move |status: StatusId| {
                let is_collapsed = collapsed.peek().contains(&status);
                collapsed.with_mut(|current| {
                    *current = toggled_ids(current, status, !is_collapsed);
                });
            }
        });
        let start_draft = EventHandler::new({
            let draft_status = draft_status.clone();
            let scope = scope.clone();
            move |status: StatusId| {
                let shown_scope = *scope.peek();
                let is_hidden_by_scope = !is_in_scope(status, shown_scope);
                if is_hidden_by_scope {
                    scope.set(Scope::Active);
                }
                collapsed.with_mut(|current| current.retain(|item| *item != status));
                draft_status.set(Some(status));
            }
        });
        let create_task = EventHandler::new({
            let draft_status = draft_status.clone();
            move |(status, title): (StatusId, String)| {
                let number = next_task_number_of(&tasks.peek());
                let task = new_task_of(number, status, title);
                tasks.with_mut(|current| current.insert(0, task));
                draft_status.set(None);
            }
        });
        let cancel_draft = EventHandler::new(move |()| draft_status.set(None));
        let toggle_filter = {
            let filters = filters.clone();
            move |(key, value, is_included): (FilterKey, &'static str, bool)| {
                filters.with_mut(|current| {
                    *current = toggled_filters(current, key, value, is_included);
                });
            }
        };
        let clear_filters = EventHandler::new({
            let query = query.clone();
            move |()| {
                query.set(String::new());
                filters.set(Filters::default());
            }
        });
        let new_task = EventHandler::new({
            let start_draft = start_draft.clone();
            move |()| start_draft.call(NEW_TASK_STATUS)
        });
        let show_active = EventHandler::new({
            let scope = scope.clone();
            move |()| scope.set(Scope::Active)
        });

        let shown_selected_ids = shown_selected;
        let mut pane_view = {
            let clear_filters = clear_filters.clone();
            let new_task = new_task.clone();
            move |pane: Pane| -> AnyElement {
                match pane {
                    Pane::List(shown_groups) => Roots::new()
                        .child(ColumnLabels::new(selection).on_toggle_all({
                            let toggle_all = toggle_all.clone();
                            move |event| toggle_all.call(event)
                        }))
                        .children(
                            TaskGroups::new(
                                shown_groups,
                                shown_selected_ids.clone(),
                                current_collapsed.clone(),
                                handlers.clone(),
                            )
                            .when_some(current_draft, |parent, draft_status| {
                                parent.draft_status(draft_status)
                            })
                            .on_toggle_collapsed({
                                let toggle_collapsed = toggle_collapsed.clone();
                                move |event| toggle_collapsed.call(event)
                            })
                            .on_start_draft({
                                let start_draft = start_draft.clone();
                                move |event| start_draft.call(event)
                            })
                            .on_create({
                                let create_task = create_task.clone();
                                move |event| create_task.call(event)
                            })
                            .on_cancel_draft({
                                let cancel_draft = cancel_draft.clone();
                                move |event| cancel_draft.call(event)
                            })
                            .roots(window, cx),
                        )
                        .into_any_element(),
                    Pane::Filtered(view) => FilteredEmpty::new(view.scope, view.filters)
                        .query(view.query.clone())
                        .scope_total(view.scope_total)
                        .on_clear({
                            let clear_filters = clear_filters.clone();
                            move |event| clear_filters.call(event)
                        })
                        .into_any_element(),
                    Pane::Empty(shown_scope) => ScopeEmpty::new(shown_scope)
                        .on_new_task({
                            let new_task = new_task.clone();
                            move |event| new_task.call(event)
                        })
                        .on_show_active({
                            let show_active = show_active.clone();
                            move |event| show_active.call(event)
                        })
                        .into_any_element(),
                }
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(28.0))
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_3()
                            .pt_4()
                            .pb_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Tasks"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(header_meta),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .on_click(move |_| new_task.call(()))
                                    .child(PlusIcon::new())
                                    .child("New task"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                ScopeSwitch::new(current_scope, scope_counts)
                                    .on_change(move |next: Scope| scope.set(next)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_full()
                                            .items_center()
                                            .gap_2()
                                            .at_container(px(576.0), |look| {
                                                look.ml_auto().w_auto()
                                            }),
                                    )
                                    .child(
                                        SearchField::new()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .at_container(px(576.0), |look| {
                                                        look.w_56().flex_none()
                                                    }),
                                            )
                                            .value(current_query)
                                            .on_change(move |text: String| query.set(text))
                                            .placeholder("Search tasks"),
                                    )
                                    .child(
                                        FilterMenu::new(scope_tasks, current_filters)
                                            .on_toggle(toggle_filter)
                                            .on_clear(move |event| clear_filters.call(event)),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative().min_h_0().flex_1())
                    .child(
                        div()
                            .look(Look::new().absolute().inset_0().overflow_y_scroll())
                            .children(pane_rows.into_iter().map(|row| {
                                PaneRow::new(row.presence)
                                    .key(row.key)
                                    .is_list(row.key == "list")
                                    .child(pane_view(row.item))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pointer_events_none()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom_4()
                                    .flex()
                                    .justify_center()
                                    .px_3(),
                            )
                            .child(
                                SelectionBar::new(selected_tasks)
                                    .on_status(bar_status)
                                    .on_priority(bar_priority)
                                    .on_assignee(bar_assignee)
                                    .on_clear(clear_selection),
                            ),
                    ),
            )
    }
}

pub(super) fn follow_escape_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_escape = pressed.key == WebKey::Escape;
            let is_wanted = is_escape && !pressed.is_typing && !pressed.is_in_menu;
            if is_wanted {
                let _ = item.send(true);
            }
            false
        });
        let _ = item.recv::<bool>().await;
    })
}
