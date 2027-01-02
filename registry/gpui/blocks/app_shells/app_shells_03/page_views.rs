use std::borrow::Cow;

use gpui::{Empty, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, CircleIcon, FolderIcon, Icon, InboxIcon, PlusIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::data::{
    CURRENT_USER_ID, EmptyPage, Notification, Person, Project, Task, number_label_of, person_of,
    project_of,
};
use super::sidebar_parts::PersonAvatar;

fn list_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

fn toggle_button_look() -> Look {
    Look::new()
        .m_neg_1()
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn notification_button_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .px_3()
        .py_2p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn row_avatar_look() -> Look {
    Look::new().size_6().text_size(px(10.0))
}

fn large_row_avatar_look() -> Look {
    Look::new().size_7().text_size(px(10.0))
}

fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

struct AnimatedRow {
    key: Key,
    presence: PresenceRow,
    children: Vec<AnyElement>,
}

component!(AnimatedRow);

impl AnimatedRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            children: Vec::new(),
        }
    }
}

impl ParentElement for AnimatedRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AnimatedRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, children, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .children(children)
            .carried(presence)
    }
}

struct PageToolbar {
    key: Key,
    title: String,
    meta: String,
    children: Vec<AnyElement>,
}

component!(PageToolbar);

impl PageToolbar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            meta: String::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = meta.into();
        self
    }
}

impl ParentElement for PageToolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PageToolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            meta,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_4()
                    .py_3()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(meta),
                    ),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_2())
                    .children(children),
            )
    }
}

struct PageBody {
    key: Key,
    children: Vec<AnyElement>,
}

component!(PageBody);

impl PageBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for PageBody {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PageBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(
                Look::new()
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .p_4()
                    .md(|look| look.p_6()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().w_full().max_w(rems(56.0)))
                    .children(children),
            )
    }
}

fn empty_state(
    icon: Icon,
    title: &'static str,
    line: &'static str,
    action: AnyElement,
) -> AnyElement {
    div()
        .look(
            Look::new()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .px_4()
                .py_16()
                .text_center(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .size_10()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(icon.draw().look(Look::new().size_5()).into_any_element()),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col().gap_1())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM)
                                .balance(),
                        )
                        .child(title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .max_w_80()
                                .text_size(px(13.0))
                                .balance(),
                        )
                        .child(line),
                ),
        )
        .child(action)
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Active,
    Done,
}

fn scope_value_of(scope: Scope) -> &'static str {
    match scope {
        Scope::Active => "active",
        Scope::Done => "done",
    }
}

fn scope_of(value: &str) -> Option<Scope> {
    match value {
        "active" => Some(Scope::Active),
        "done" => Some(Scope::Done),
        _ => None,
    }
}

fn is_in_scope(task: &Task, scope: Scope) -> bool {
    if scope == Scope::Done {
        return task.is_done;
    }
    !task.is_done
}

fn tasks_in_scope(tasks: &[Task], scope: Scope) -> Vec<Task> {
    let kept = tasks.iter().filter(|task| is_in_scope(task, scope));
    kept.copied().collect()
}

fn count_in_scope(tasks: &[Task], scope: Scope) -> usize {
    let kept = tasks.iter().filter(|task| is_in_scope(task, scope));
    kept.count()
}

fn task_key_of(task: &Task) -> u32 {
    task.number
}

fn toggle_label_of(task: &Task) -> String {
    let number = number_label_of(task);
    if task.is_done {
        return format!("Reopen {number}");
    }
    format!("Mark {number} as done")
}

fn title_look_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .min_w_0()
            .flex_1()
            .truncate()
            .text_size(px(13.0))
            .text_color(theme().muted_foreground);
    }
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
}

struct StatusGlyph {
    key: Key,
    is_done: bool,
}

component!(StatusGlyph);

impl StatusGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_done: false,
        }
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }
}

impl RenderOnce for StatusGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_done, .. } = self;

        if is_done {
            return CircleCheckIcon::new()
                .look(Look::new().text_color(theme().success_foreground).size_4())
                .into_any_element();
        }
        CircleIcon::new()
            .look(Look::new().text_color(theme().muted_foreground).size_4())
            .into_any_element()
    }
}

struct TaskRow {
    key: Key,
    task: Task,
    show_assignee: bool,
    on_toggle: EventHandler<u32>,
}

component!(TaskRow);

impl TaskRow {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
            show_assignee: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn show_assignee(mut self, show_assignee: bool) -> Self {
        self.show_assignee = show_assignee;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            task,
            show_assignee,
            on_toggle,
            ..
        } = self;

        let project = project_of(task.project_id);
        let assignee = person_of(task.assignee_id);
        let number = number_label_of(&task);
        let toggle_label = toggle_label_of(&task);
        let title_look = title_look_of(task.is_done);
        div()
            .look(Look::new().flex().h_10().items_center().gap_3().px_3())
            .child(
                html::button()
                    .look(toggle_button_look())
                    .aria_label(toggle_label)
                    .on_click({
                        let task = task.clone();
                        move |_| on_toggle.call(task.number)
                    })
                    .child(StatusGlyph::new().is_done(task.is_done)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w(rems(3.5))
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(number),
            )
            .child(div().look(title_look).child(task.title))
            .child(
                Badge::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .sm(|look| look.flex()),
                    )
                    .variant(BadgeVariant::Secondary)
                    .child(project.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .w_20()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .md(|look| look.block()),
                    )
                    .child(task.due),
            )
            .when(show_assignee, |parent| {
                parent.child(PersonAvatar::new(assignee).look(row_avatar_look()))
            })
    }
}

struct TaskList {
    key: Key,
    visible: Vec<Task>,
    show_assignee: bool,
    on_toggle: EventHandler<u32>,
}

component!(TaskList);

impl TaskList {
    #[track_caller]
    pub fn new(visible: Vec<Task>) -> Self {
        Self {
            key: Key::here(),
            visible,
            show_assignee: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn show_assignee(mut self, show_assignee: bool) -> Self {
        self.show_assignee = show_assignee;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TaskList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            visible,
            show_assignee,
            on_toggle,
            ..
        } = self;

        let list = use_presence_list(window, cx, &visible, task_key_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(list_surface_look())
            .role(Role::List)
            .children(rows.into_iter().map(|row| {
                AnimatedRow::new(row.presence)
                    .key(row.key.to_string())
                    .child(
                        TaskRow::new(row.item)
                            .show_assignee(show_assignee)
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            }),
                    )
            }))
    }
}

pub struct TaskListPage {
    key: Key,
    title: String,
    tasks: Vec<Task>,
    show_assignee: bool,
    on_toggle_task: EventHandler<u32>,
    on_create_task: EventHandler<()>,
}

roots!(TaskListPage);

#[allow(dead_code)]
impl TaskListPage {
    #[track_caller]
    pub fn new(tasks: Vec<Task>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            tasks,
            show_assignee: false,
            on_toggle_task: Callback::new(|_| {}),
            on_create_task: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn show_assignee(mut self, show_assignee: bool) -> Self {
        self.show_assignee = show_assignee;
        self
    }

    pub fn on_toggle_task(mut self, on_toggle_task: impl Fn(u32) + 'static) -> Self {
        self.on_toggle_task = Callback::new(on_toggle_task);
        self
    }

    pub fn on_create_task(mut self, on_create_task: impl Fn(()) + 'static) -> Self {
        self.on_create_task = Callback::new(on_create_task);
        self
    }
}

impl RenderRoots for TaskListPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            title,
            tasks,
            show_assignee,
            on_toggle_task,
            on_create_task,
            ..
        } = self;

        let scope = use_signal(window, cx, || Scope::Active);
        let current_scope = scope();
        let active_count = count_in_scope(&tasks, Scope::Active);
        let done_count = count_in_scope(&tasks, Scope::Done);
        let visible = tasks_in_scope(&tasks, current_scope);
        let is_empty = visible.is_empty();
        let is_active_scope = current_scope == Scope::Active;
        let shows_active_empty = is_empty && is_active_scope;
        let shows_done_empty = is_empty && !is_active_scope;
        let meta = count_label(active_count, "open task", "open tasks");
        let scope_value = scope_value_of(current_scope);
        let change_scope = {
            let scope = scope.clone();
            move |value: String| {
                if let Some(next) = scope_of(&value) {
                    scope.set(next);
                }
            }
        };
        Roots::new()
            .child(
                PageToolbar::new()
                    .title(title)
                    .meta(meta)
                    .child(
                        Tabs::new()
                            .value(scope_value)
                            .on_value_change(change_scope)
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Tasks to show")
                                    .child(
                                        TabsTab::new().value("active").child("Active").child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(active_count.to_string()),
                                        ),
                                    )
                                    .child(
                                        TabsTab::new().value("done").child("Done").child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(done_count.to_string()),
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .on_click(move |_| on_create_task.call(()))
                            .child(PlusIcon::new())
                            .child("New task"),
                    ),
            )
            .child(
                PageBody::new()
                    .when(shows_active_empty, |parent| {
                        parent.child(empty_state(
                            CircleCheckIcon,
                            "Nothing left to do",
                            "Every task on this list is done",
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let scope = scope.clone();
                                    move |_| scope.set(Scope::Done)
                                })
                                .child("Show done tasks")
                                .into_any_element(),
                        ))
                    })
                    .when(shows_done_empty, |parent| {
                        parent.child(empty_state(
                            CircleIcon,
                            "No finished task yet",
                            "Tasks you mark as done move here",
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| scope.set(Scope::Active))
                                .child("Show active tasks")
                                .into_any_element(),
                        ))
                    })
                    .when(!is_empty, |parent| {
                        parent.child(
                            TaskList::new(visible)
                                .show_assignee(show_assignee)
                                .on_toggle(move |event| on_toggle_task.call(event)),
                        )
                    }),
            )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InboxScope {
    Unread,
    All,
}

fn inbox_scope_value_of(scope: InboxScope) -> &'static str {
    match scope {
        InboxScope::Unread => "unread",
        InboxScope::All => "all",
    }
}

fn inbox_scope_of(value: &str) -> Option<InboxScope> {
    match value {
        "unread" => Some(InboxScope::Unread),
        "all" => Some(InboxScope::All),
        _ => None,
    }
}

fn unread_of(notifications: &[Notification]) -> Vec<Notification> {
    let kept = notifications.iter().filter(|note| note.is_unread);
    kept.copied().collect()
}

fn notification_key_of(notification: &Notification) -> &'static str {
    notification.id
}

struct NotificationRow {
    key: Key,
    notification: Notification,
    on_read: EventHandler<&'static str>,
}

component!(NotificationRow);

impl NotificationRow {
    #[track_caller]
    pub fn new(notification: Notification) -> Self {
        Self {
            key: Key::here(),
            notification,
            on_read: Callback::new(|_| {}),
        }
    }

    pub fn on_read(mut self, on_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_read = Callback::new(on_read);
        self
    }
}

impl RenderOnce for NotificationRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            notification,
            on_read,
            ..
        } = self;

        let actor = person_of(notification.actor_id);
        html::button()
            .look(notification_button_look())
            .on_click({
                let notification = notification.clone();
                move |_| on_read.call(notification.id)
            })
            .child(
                div()
                    .look(Look::new().flex().w_1p5().flex_shrink_0().justify_center())
                    .when(notification.is_unread, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().bg(theme().primary).size_1p5().rounded_full())
                                .child(div().look(Look::new().sr_only()).child("Unread")),
                        )
                    }),
            )
            .child(PersonAvatar::new(actor).look(large_row_avatar_look()))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        html::sentence()
                            .look(Look::new().block().truncate().text_size(px(13.0)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(actor.name),
                            )
                            .child(format!(" {}", notification.action)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(notification.subject),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(notification.time),
            )
    }
}

struct NotificationList {
    key: Key,
    visible: Vec<Notification>,
    on_read: EventHandler<&'static str>,
}

component!(NotificationList);

impl NotificationList {
    #[track_caller]
    pub fn new(visible: Vec<Notification>) -> Self {
        Self {
            key: Key::here(),
            visible,
            on_read: Callback::new(|_| {}),
        }
    }

    pub fn on_read(mut self, on_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_read = Callback::new(on_read);
        self
    }
}

impl RenderOnce for NotificationList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            visible, on_read, ..
        } = self;

        let list = use_presence_list(
            window,
            cx,
            &visible,
            notification_key_of,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(list_surface_look())
            .role(Role::List)
            .children(rows.into_iter().map(|row| {
                AnimatedRow::new(row.presence).key(row.key).child(
                    NotificationRow::new(row.item).on_read({
                        let on_read = on_read.clone();
                        move |event| on_read.call(event)
                    }),
                )
            }))
    }
}

pub struct InboxPage {
    key: Key,
    notifications: Vec<Notification>,
    on_read: EventHandler<&'static str>,
    on_read_all: EventHandler<()>,
}

roots!(InboxPage);

#[allow(dead_code)]
impl InboxPage {
    #[track_caller]
    pub fn new(notifications: Vec<Notification>) -> Self {
        Self {
            key: Key::here(),
            notifications,
            on_read: Callback::new(|_| {}),
            on_read_all: Callback::new(|_| {}),
        }
    }

    pub fn on_read(mut self, on_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_read = Callback::new(on_read);
        self
    }

    pub fn on_read_all(mut self, on_read_all: impl Fn(()) + 'static) -> Self {
        self.on_read_all = Callback::new(on_read_all);
        self
    }
}

impl RenderRoots for InboxPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            notifications,
            on_read,
            on_read_all,
            ..
        } = self;

        let scope = use_signal(window, cx, || InboxScope::Unread);
        let current_scope = scope();
        let unread_notifications = unread_of(&notifications);
        let unread_count = unread_notifications.len();
        let has_unread = unread_count > 0;
        let is_unread_scope = current_scope == InboxScope::Unread;
        let mut visible = notifications;
        if is_unread_scope {
            visible = unread_notifications;
        }
        let is_empty = visible.is_empty();
        let meta = count_label(unread_count, "unread", "unread");
        let scope_value = inbox_scope_value_of(current_scope);
        let change_scope = {
            let scope = scope.clone();
            move |value: String| {
                if let Some(next) = inbox_scope_of(&value) {
                    scope.set(next);
                }
            }
        };
        Roots::new()
            .child(
                PageToolbar::new()
                    .title("Inbox")
                    .meta(meta)
                    .child(
                        Tabs::new()
                            .value(scope_value)
                            .on_value_change(change_scope)
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Notifications to show")
                                    .child(TabsTab::new().value("unread").child("Unread"))
                                    .child(TabsTab::new().value("all").child("All")),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .disabled(!has_unread)
                            .on_click(move |_| on_read_all.call(()))
                            .child("Mark all as read"),
                    ),
            )
            .child(
                PageBody::new()
                    .when(is_empty, |parent| {
                        parent.child(empty_state(
                            InboxIcon,
                            "You are all caught up",
                            "Earlier notifications stay under All",
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| scope.set(InboxScope::All))
                                .child("Show all notifications")
                                .into_any_element(),
                        ))
                    })
                    .when(!is_empty, |parent| {
                        parent.child(
                            NotificationList::new(visible)
                                .on_read(move |event| on_read.call(event)),
                        )
                    }),
            )
    }
}

fn project_key_of(project: &Project) -> Cow<'static, str> {
    project.id.clone()
}

fn is_open_task_of(task: &Task, project_id: &str) -> bool {
    let is_of_project = task.project_id == project_id;
    is_of_project && !task.is_done
}

fn open_count_of(tasks: &[Task], project_id: &str) -> usize {
    let open_tasks = tasks
        .iter()
        .filter(|task| is_open_task_of(task, project_id));
    open_tasks.count()
}

struct ProjectRow {
    key: Key,
    project: Project,
    open_count: usize,
}

component!(ProjectRow);

impl ProjectRow {
    #[track_caller]
    pub fn new(project: Project) -> Self {
        Self {
            key: Key::here(),
            project,
            open_count: 0,
        }
    }

    pub fn open_count(mut self, open_count: usize) -> Self {
        self.open_count = open_count;
        self
    }
}

impl RenderOnce for ProjectRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            project,
            open_count,
            ..
        } = self;

        let lead = person_of(project.lead_id);
        let open_label = count_label(open_count, "open task", "open tasks");
        div()
            .look(Look::new().flex().h_12().items_center().gap_3().px_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_7()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md),
                    )
                    .child(FolderIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(project.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(open_label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .w(rems(9.0))
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .sm(|look| look.flex()),
                    )
                    .child(PersonAvatar::new(lead).look(row_avatar_look()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(lead.name),
                    ),
            )
    }
}

pub struct ProjectsPage {
    key: Key,
    projects: Vec<Project>,
    tasks: Vec<Task>,
    on_create_project: EventHandler<()>,
}

roots!(ProjectsPage);

#[allow(dead_code)]
impl ProjectsPage {
    #[track_caller]
    pub fn new(projects: Vec<Project>, tasks: Vec<Task>) -> Self {
        Self {
            key: Key::here(),
            projects,
            tasks,
            on_create_project: Callback::new(|_| {}),
        }
    }

    pub fn on_create_project(mut self, on_create_project: impl Fn(()) + 'static) -> Self {
        self.on_create_project = Callback::new(on_create_project);
        self
    }
}

impl RenderRoots for ProjectsPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            projects,
            tasks,
            on_create_project,
            ..
        } = self;

        let meta = count_label(projects.len(), "project", "projects");
        let list = use_presence_list(window, cx, &projects, project_key_of, PresenceMode::Sync);
        let rows = list.rows();
        Roots::new()
            .child(
                PageToolbar::new().title("Projects").meta(meta).child(
                    Button::new()
                        .on_click(move |_| on_create_project.call(()))
                        .child(PlusIcon::new())
                        .child("New project"),
                ),
            )
            .child(
                PageBody::new().child(div().look(list_surface_look()).role(Role::List).children(
                    rows.into_iter().map(|row| {
                        AnimatedRow::new(row.presence)
                            .key(row.key.to_string())
                            .child(
                                ProjectRow::new(row.item.clone())
                                    .open_count(open_count_of(&tasks, &row.item.id)),
                            )
                    }),
                )),
            )
    }
}

pub struct MembersPage {
    key: Key,
    people: &'static [Person],
}

roots!(MembersPage);

#[allow(dead_code)]
impl MembersPage {
    #[track_caller]
    pub fn new(people: &'static [Person]) -> Self {
        Self {
            key: Key::here(),
            people,
        }
    }
}

impl RenderRoots for MembersPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { people, .. } = self;

        let meta = count_label(people.len(), "member", "members");
        Roots::new()
            .child(PageToolbar::new().title("Members").meta(meta))
            .child(
                PageBody::new().child(div().look(list_surface_look()).role(Role::List).children(
                    people.iter().map(|person| {
                        div()
                            .id(person.id)
                            .look(Look::new().flex().h_12().items_center().gap_3().px_3())
                            .child(PersonAvatar::new(person).look(large_row_avatar_look()))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .items_center()
                                            .gap_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(person.name),
                                    )
                                    .when(person.id == CURRENT_USER_ID, |parent| {
                                        parent.child(
                                            Badge::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground),
                                                )
                                                .variant(BadgeVariant::Secondary)
                                                .child("You"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(person.role),
                            )
                    }),
                )),
            )
    }
}

pub fn empty_page_view(
    title: &'static str,
    meta: String,
    icon: Icon,
    page: &'static EmptyPage,
) -> Roots {
    Roots::new()
        .child(PageToolbar::new().title(title).meta(meta))
        .child(PageBody::new().child(empty_state(
            icon,
            page.title,
            page.line,
            Empty.into_any_element(),
        )))
}
