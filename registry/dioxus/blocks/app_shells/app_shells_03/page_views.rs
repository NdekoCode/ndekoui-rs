use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleCheckIcon, CircleIcon, FolderIcon, Icon, IconProps, InboxIcon, PlusIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::data::{
    CURRENT_USER_ID, EmptyPage, Notification, Person, Project, Task, number_label_of, person_of,
    project_of,
};
use super::sidebar_parts::PersonAvatar;

const LIST_SURFACE: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

const TOGGLE_BUTTON: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 -m-1 flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const NOTIFICATION_BUTTON: &str = "hover:bg-foreground/[0.025] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 px-3 py-2.5 text-left outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const ROW_AVATAR: &str = "size-6 text-[10px]";

const LARGE_ROW_AVATAR: &str = "size-7 text-[10px]";

/// Rows that join or leave a list open and close their own height; under reduced motion they
/// only fade.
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

/// A row of a list that opens into its place and closes when it leaves.
#[component]
fn AnimatedRow(presence: PresenceRow, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// The title of a page, a count beside it, and its controls on the right.
#[component]
fn PageToolbar(#[props(into)] title: String, meta: String, children: Element) -> Element {
    rsx! {
        div { class: "flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
            div { class: "flex min-w-0 items-baseline gap-2",
                h1 { class: "truncate text-lg font-semibold text-balance", "{title}" }
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{meta}"
                }
            }
            div { class: "ml-auto flex items-center gap-2", {children} }
        }
    }
}

/// The scrolling body of a page, its content in a centred column.
#[component]
fn PageBody(children: Element) -> Element {
    rsx! {
        div { class: "min-h-0 flex-1 overflow-y-auto p-4 md:p-6",
            div { class: "mx-auto w-full max-w-4xl", {children} }
        }
    }
}

/// What a page shows when it has nothing to list. A plain function, as it takes an icon,
/// which props cannot compare.
fn empty_state(icon: Icon, title: &'static str, line: &'static str, action: Element) -> Element {
    let props = IconProps {
        class: Some("size-5".to_string()),
        ..IconProps::default()
    };
    rsx! {
        div { class: "flex flex-col items-center gap-3 px-4 py-16 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg",
                {icon(props)}
            }
            div { class: "flex flex-col gap-1",
                p { class: "text-sm font-medium text-balance", "{title}" }
                p { class: "text-muted-foreground max-w-xs text-[13px] text-balance",
                    "{line}"
                }
            }
            {action}
        }
    }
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

fn title_class_of(is_done: bool) -> &'static str {
    if is_done {
        return "min-w-0 flex-1 truncate text-[13px] text-muted-foreground";
    }
    "min-w-0 flex-1 truncate text-[13px]"
}

/// The circle of a task, checked once it is done.
#[component]
fn StatusGlyph(is_done: bool) -> Element {
    if is_done {
        return rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        };
    }
    rsx! {
        CircleIcon { class: "text-muted-foreground size-4" }
    }
}

/// A task: its status button, number, title, project, due date and, on team lists, its
/// assignee.
#[component]
fn TaskRow(task: Task, show_assignee: bool, on_toggle: EventHandler<u32>) -> Element {
    let project = project_of(task.project_id);
    let assignee = person_of(task.assignee_id);
    let number = number_label_of(&task);
    let toggle_label = toggle_label_of(&task);
    let title_class = title_class_of(task.is_done);
    rsx! {
        div { class: "flex h-10 items-center gap-3 px-3",
            button {
                r#type: "button",
                aria_label: toggle_label,
                onclick: move |_| on_toggle.call(task.number),
                class: TOGGLE_BUTTON,
                StatusGlyph { is_done: task.is_done }
            }
            span { class: "text-muted-foreground w-14 shrink-0 text-xs tabular-nums",
                "{number}"
            }
            span { class: title_class, "{task.title}" }
            Badge {
                variant: BadgeVariant::Secondary,
                class: "text-muted-foreground hidden sm:inline-flex",
                "{project.name}"
            }
            span { class: "text-muted-foreground hidden w-20 shrink-0 text-right text-xs md:block",
                "{task.due}"
            }
            if show_assignee {
                PersonAvatar { person: assignee, class: ROW_AVATAR }
            }
        }
    }
}

/// The tasks of the scope, each opening into its place and closing when it leaves.
#[component]
fn TaskList(visible: Vec<Task>, show_assignee: bool, on_toggle: EventHandler<u32>) -> Element {
    let list = use_presence_list(&visible, task_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        ul { class: LIST_SURFACE,
            for row in rows {
                AnimatedRow { key: "{row.key}", presence: row.presence,
                    TaskRow { task: row.item, show_assignee, on_toggle }
                }
            }
        }
    }
}

/// A list of tasks with its active and done tabs; the empty tab offers the other one.
#[component]
pub fn TaskListPage(
    title: String,
    tasks: Vec<Task>,
    show_assignee: bool,
    on_toggle_task: EventHandler<u32>,
    on_create_task: EventHandler<()>,
) -> Element {
    let mut scope = use_signal(|| Scope::Active);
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
    let change_scope = move |value: String| {
        if let Some(next) = scope_of(&value) {
            scope.set(next);
        }
    };
    rsx! {
        PageToolbar { title, meta,
            Tabs { value: scope_value, on_value_change: change_scope,
                TabsList {
                    variant: TabsListVariant::Segmented,
                    aria_label: "Tasks to show",
                    TabsTab { value: "active",
                        "Active"
                        span { class: "text-muted-foreground text-xs tabular-nums", "{active_count}" }
                    }
                    TabsTab { value: "done",
                        "Done"
                        span { class: "text-muted-foreground text-xs tabular-nums", "{done_count}" }
                    }
                }
            }
            Button { onclick: move |_| on_create_task.call(()),
                PlusIcon {}
                "New task"
            }
        }
        PageBody {
            if shows_active_empty {
                {
                    empty_state(
                        CircleCheckIcon,
                        "Nothing left to do",
                        "Every task on this list is done",
                        rsx! {
                            Button { variant: ButtonVariant::Outline, onclick: move |_| scope.set(Scope::Done), "Show done tasks" }
                        },
                    )
                }
            }
            if shows_done_empty {
                {
                    empty_state(
                        CircleIcon,
                        "No finished task yet",
                        "Tasks you mark as done move here",
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: move |_| scope.set(Scope::Active),
                                "Show active tasks"
                            }
                        },
                    )
                }
            }
            if !is_empty {
                TaskList {
                    visible,
                    show_assignee,
                    on_toggle: on_toggle_task,
                }
            }
        }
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

/// A notification: the unread dot, who did what, on what and when. A click reads it.
#[component]
fn NotificationRow(notification: Notification, on_read: EventHandler<&'static str>) -> Element {
    let actor = person_of(notification.actor_id);
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| on_read.call(notification.id),
            class: NOTIFICATION_BUTTON,
            span { class: "flex w-1.5 shrink-0 justify-center",
                if notification.is_unread {
                    span { class: "bg-primary size-1.5 rounded-full",
                        span { class: "sr-only", "Unread" }
                    }
                }
            }
            PersonAvatar { person: actor, class: LARGE_ROW_AVATAR }
            span { class: "min-w-0 flex-1",
                span { class: "block truncate text-[13px]",
                    span { class: "font-medium", "{actor.name}" }
                    " {notification.action}"
                }
                span { class: "text-muted-foreground block truncate text-xs", "{notification.subject}" }
            }
            span { class: "text-muted-foreground shrink-0 text-xs", "{notification.time}" }
        }
    }
}

/// The notifications of the scope, each opening into its place and closing when it leaves.
#[component]
fn NotificationList(visible: Vec<Notification>, on_read: EventHandler<&'static str>) -> Element {
    let list = use_presence_list(&visible, notification_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        ul { class: LIST_SURFACE,
            for row in rows {
                AnimatedRow { key: "{row.key}", presence: row.presence,
                    NotificationRow { notification: row.item, on_read }
                }
            }
        }
    }
}

/// The inbox: unread notifications first, a click reads one, and all can be read at once.
#[component]
pub fn InboxPage(
    notifications: Vec<Notification>,
    on_read: EventHandler<&'static str>,
    on_read_all: EventHandler<()>,
) -> Element {
    let mut scope = use_signal(|| InboxScope::Unread);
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
    let change_scope = move |value: String| {
        if let Some(next) = inbox_scope_of(&value) {
            scope.set(next);
        }
    };
    rsx! {
        PageToolbar { title: "Inbox", meta,
            Tabs { value: scope_value, on_value_change: change_scope,
                TabsList {
                    variant: TabsListVariant::Segmented,
                    aria_label: "Notifications to show",
                    TabsTab { value: "unread", "Unread" }
                    TabsTab { value: "all", "All" }
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                disabled: !has_unread,
                onclick: move |_| on_read_all.call(()),
                "Mark all as read"
            }
        }
        PageBody {
            if is_empty {
                {
                    empty_state(
                        InboxIcon,
                        "You are all caught up",
                        "Earlier notifications stay under All",
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: move |_| scope.set(InboxScope::All),
                                "Show all notifications"
                            }
                        },
                    )
                }
            }
            if !is_empty {
                NotificationList { visible, on_read }
            }
        }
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

/// A project: its open tasks and its lead.
#[component]
fn ProjectRow(project: Project, open_count: usize) -> Element {
    let lead = person_of(project.lead_id);
    let open_label = count_label(open_count, "open task", "open tasks");
    rsx! {
        div { class: "flex h-12 items-center gap-3 px-3",
            span { class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md",
                FolderIcon { class: "size-4" }
            }
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{project.name}" }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{open_label}" }
            span { class: "hidden w-36 shrink-0 items-center gap-2 sm:flex",
                PersonAvatar { person: lead, class: ROW_AVATAR }
                span { class: "text-muted-foreground truncate text-xs", "{lead.name}" }
            }
        }
    }
}

/// The projects with their open tasks and their lead; a new one opens at the end.
#[component]
pub fn ProjectsPage(
    projects: Vec<Project>,
    tasks: Vec<Task>,
    on_create_project: EventHandler<()>,
) -> Element {
    let meta = count_label(projects.len(), "project", "projects");
    let list = use_presence_list(&projects, project_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        PageToolbar { title: "Projects", meta,
            Button { onclick: move |_| on_create_project.call(()),
                PlusIcon {}
                "New project"
            }
        }
        PageBody {
            ul { class: LIST_SURFACE,
                for row in rows {
                    AnimatedRow { key: "{row.key}", presence: row.presence,
                        ProjectRow {
                            open_count: open_count_of(&tasks, &row.item.id),
                            project: row.item,
                        }
                    }
                }
            }
        }
    }
}

/// The people of the workspace, the viewer marked.
#[component]
pub fn MembersPage(people: &'static [Person]) -> Element {
    let meta = count_label(people.len(), "member", "members");
    rsx! {
        PageToolbar { title: "Members", meta }
        PageBody {
            ul { class: LIST_SURFACE,
                for person in people.iter() {
                    li {
                        key: "{person.id}",
                        class: "flex h-12 items-center gap-3 px-3",
                        PersonAvatar { person, class: LARGE_ROW_AVATAR }
                        span { class: "flex min-w-0 flex-1 items-center gap-2",
                            span { class: "truncate text-[13px] font-medium", "{person.name}" }
                            if person.id == CURRENT_USER_ID {
                                Badge {
                                    variant: BadgeVariant::Secondary,
                                    class: "text-muted-foreground",
                                    "You"
                                }
                            }
                        }
                        span { class: "text-muted-foreground truncate text-xs", "{person.role}" }
                    }
                }
            }
        }
    }
}

/// A page of the team that has nothing to show yet. A plain function, as it takes an icon,
/// which props cannot compare.
pub fn empty_page_view(
    title: &'static str,
    meta: String,
    icon: Icon,
    page: &'static EmptyPage,
) -> Element {
    rsx! {
        PageToolbar { title, meta }
        PageBody { {empty_state(icon, page.title, page.line, rsx! {})} }
    }
}
