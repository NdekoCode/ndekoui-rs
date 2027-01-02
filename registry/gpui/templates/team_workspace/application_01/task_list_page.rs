use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

pub const NEW_TASK_STATUS: StatusId = StatusId::Todo;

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
    is_list.then_some("My tasks")
}

fn pane_look_of(is_list: bool) -> Option<Look> {
    is_list.then(|| Look::new().pb_6())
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

struct TaskGroups {
    key: Key,
    groups: Vec<TaskGroupData>,
    open_task_id: Option<u32>,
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
        collapsed: Vec<StatusId>,
        handlers: TaskRowHandlers,
    ) -> Self {
        Self {
            key: Key::here(),
            groups,
            open_task_id: None,
            collapsed,
            draft_status: None,
            on_toggle_collapsed: Callback::new(|_| {}),
            on_start_draft: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
            on_cancel_draft: Callback::new(|_| {}),
            handlers,
        }
    }

    pub fn open_task_id(mut self, open_task_id: u32) -> Self {
        self.open_task_id = Some(open_task_id);
        self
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
            open_task_id,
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
            TaskGroup::new(row.key, row.presence, row.item.tasks, handlers.clone())
                .key(row.key.value())
                .when_some(open_task_id, |parent, open_task_id| {
                    parent.open_task_id(open_task_id)
                })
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

pub struct TaskListPage {
    key: Key,
    tasks: Vec<Task>,
    open_task_id: Option<u32>,
    draft_status: Option<StatusId>,
    on_draft_status_change: EventHandler<Option<StatusId>>,
    on_open_task: EventHandler<(u32, Vec<u32>)>,
    on_patch_task: EventHandler<(u32, TaskPatch)>,
    on_create_task: EventHandler<(StatusId, String)>,
}

component!(TaskListPage);

#[allow(dead_code)]
impl TaskListPage {
    #[track_caller]
    pub fn new(tasks: Vec<Task>) -> Self {
        Self {
            key: Key::here(),
            tasks,
            open_task_id: None,
            draft_status: None,
            on_draft_status_change: Callback::new(|_| {}),
            on_open_task: Callback::new(|_| {}),
            on_patch_task: Callback::new(|_| {}),
            on_create_task: Callback::new(|_| {}),
        }
    }

    pub fn open_task_id(mut self, open_task_id: u32) -> Self {
        self.open_task_id = Some(open_task_id);
        self
    }

    pub fn draft_status(mut self, draft_status: StatusId) -> Self {
        self.draft_status = Some(draft_status);
        self
    }

    pub fn on_draft_status_change(
        mut self,
        on_draft_status_change: impl Fn(Option<StatusId>) + 'static,
    ) -> Self {
        self.on_draft_status_change = Callback::new(on_draft_status_change);
        self
    }

    pub fn on_open_task(mut self, on_open_task: impl Fn((u32, Vec<u32>)) + 'static) -> Self {
        self.on_open_task = Callback::new(on_open_task);
        self
    }

    pub fn on_patch_task(mut self, on_patch_task: impl Fn((u32, TaskPatch)) + 'static) -> Self {
        self.on_patch_task = Callback::new(on_patch_task);
        self
    }

    pub fn on_create_task(mut self, on_create_task: impl Fn((StatusId, String)) + 'static) -> Self {
        self.on_create_task = Callback::new(on_create_task);
        self
    }
}

impl RenderOnce for TaskListPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tasks,
            open_task_id,
            draft_status,
            on_draft_status_change,
            on_open_task,
            on_patch_task,
            on_create_task,
            ..
        } = self;

        let scope = use_signal(window, cx, || Scope::Active);
        let query = use_signal(window, cx, String::new);
        let filters = use_signal(window, cx, Filters::default);
        let collapsed = use_signal(window, cx, Vec::<StatusId>::new);
        let placement = use_delayed_placement(window, cx);

        use_reactive_effect(window, cx, (draft_status,), {
            let collapsed = collapsed.clone();
            let scope = scope.clone();
            move |(draft_status,)| {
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
                    collapsed.with_mut(|current| {
                        *current = toggled_ids(current, status, false);
                    });
                }
            }
        });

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
        let panes = use_swap(window, cx, &pane, pane_key_of);
        let pane_rows = panes.rows();

        let known_tasks = tasks.clone();
        let change_status = EventHandler::new({
            let on_patch_task = on_patch_task.clone();
            move |(number, status): (u32, StatusId)| {
                let previous = status_in(&known_tasks, number);
                let Some(previous) = previous else {
                    return;
                };
                if previous == status {
                    return;
                }
                placement.hold(number, previous);
                on_patch_task.call((number, TaskPatch::Status(status)));
            }
        });
        let change_priority = EventHandler::new({
            let on_patch_task = on_patch_task.clone();
            move |(number, priority): (u32, PriorityId)| {
                on_patch_task.call((number, TaskPatch::Priority(priority)));
            }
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
            collapsed.with_mut(|current| {
                *current = toggled_ids(current, status, !is_collapsed);
            });
        });
        let start_draft = EventHandler::new({
            let on_draft_status_change = on_draft_status_change.clone();
            move |status: StatusId| {
                on_draft_status_change.call(Some(status));
            }
        });
        let cancel_draft = EventHandler::new({
            let on_draft_status_change = on_draft_status_change.clone();
            move |()| on_draft_status_change.call(None)
        });
        let create_task = EventHandler::new(move |(status, title): (StatusId, String)| {
            on_create_task.call((status, title));
            on_draft_status_change.call(None);
        });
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

        let mut pane_view = {
            let clear_filters = clear_filters.clone();
            let new_task = new_task.clone();
            move |pane: Pane| -> AnyElement {
                match pane {
                    Pane::List(shown_groups) => Roots::new()
                        .child(ColumnLabels::new())
                        .children(
                            TaskGroups::new(
                                shown_groups,
                                current_collapsed.clone(),
                                handlers.clone(),
                            )
                            .when_some(open_task_id, |parent, open_task_id| {
                                parent.open_task_id(open_task_id)
                            })
                            .when_some(draft_status, |parent, draft_status| {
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
            .look(Look::new().container().flex().min_h_0().flex_1().flex_col())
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
                                            .child("My tasks"),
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
                                            .placeholder("Search my tasks"),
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
                    .look(
                        Look::new()
                            .relative()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll(),
                    )
                    .children(pane_rows.into_iter().map(|row| {
                        PaneRow::new(row.presence)
                            .key(row.key)
                            .is_list(row.key == "list")
                            .child(pane_view(row.item))
                    })),
            )
    }
}
