use std::borrow::Cow;

use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleCheckIcon, CircleIcon, FolderIcon, Icon, IconProps, InboxIcon, PlusIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn AnimatedRow(presence: PresenceRow, children: Children) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            {children()}
        </li>
    }
}

/// The title of a page, a count beside it, and its controls on the right.
#[component]
fn PageToolbar(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] meta: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let controls = children.map(|children| children());
    view! {
        <div class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6">
            <div class="flex min-w-0 items-baseline gap-2">
                <h1 class="truncate text-lg font-semibold text-balance">{move || title.get()}</h1>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {move || meta.get()}
                </span>
            </div>
            <div class="ml-auto flex items-center gap-2">{controls}</div>
        </div>
    }
}

/// The scrolling body of a page, its content in a centred column.
#[component]
fn PageBody(children: Children) -> impl IntoView {
    view! {
        <div class="min-h-0 flex-1 overflow-y-auto p-4 md:p-6">
            <div class="mx-auto w-full max-w-4xl">{children()}</div>
        </div>
    }
}

/// What a page shows when it has nothing to list.
#[component]
fn EmptyState(
    icon: Icon,
    title: &'static str,
    line: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let glyph = icon(IconProps::builder().class("size-5").build());
    let action = children.map(|children| children());
    view! {
        <div class="flex flex-col items-center gap-3 px-4 py-16 text-center">
            <span class="keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg">
                {glyph}
            </span>
            <div class="flex flex-col gap-1">
                <p class="text-sm font-medium text-balance">{title}</p>
                <p class="text-muted-foreground max-w-xs text-[13px] text-balance">{line}</p>
            </div>
            {action}
        </div>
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

fn status_glyph_of(is_done: bool) -> AnyView {
    if is_done {
        return view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any();
    }
    view! { <CircleIcon class="text-muted-foreground size-4" /> }.into_any()
}

/// A task: its status button, number, title, project, due date and, on team lists, its
/// assignee.
#[component]
fn TaskRow(task: Task, show_assignee: bool, on_toggle: Callback<u32>) -> impl IntoView {
    let project = project_of(task.project_id);
    let assignee = person_of(task.assignee_id);
    let number = number_label_of(&task);
    let toggle_label = toggle_label_of(&task);
    let title_class = title_class_of(task.is_done);
    let glyph = status_glyph_of(task.is_done);
    let toggle_task = move |_| on_toggle.run(task.number);
    let avatar = show_assignee.then(|| view! { <PersonAvatar person=assignee class=ROW_AVATAR /> });
    view! {
        <div class="flex h-10 items-center gap-3 px-3">
            <button
                type="button"
                aria-label=toggle_label
                on:click=toggle_task
                class=TOGGLE_BUTTON
            >
                {glyph}
            </button>
            <span class="text-muted-foreground w-14 shrink-0 text-xs tabular-nums">{number}</span>
            <span class=title_class>{task.title}</span>
            <Badge
                variant=BadgeVariant::Secondary
                class="text-muted-foreground hidden sm:inline-flex"
            >
                {project.name}
            </Badge>
            <span class="text-muted-foreground hidden w-20 shrink-0 text-right text-xs md:block">
                {task.due}
            </span>
            {avatar}
        </div>
    }
}

/// The tasks of the scope, each opening into its place and closing when it leaves.
#[component]
fn TaskList(
    visible: Memo<Vec<Task>>,
    show_assignee: bool,
    on_toggle: Callback<u32>,
) -> impl IntoView {
    let rows = use_presence_list(visible, task_key_of, PresenceMode::Sync);
    view! {
        <ul class=LIST_SURFACE>
            <For each=move || rows.rows() key=|row| row.key let:row>
                <AnimatedRow presence=row.presence>
                    <TaskRow task=row.item show_assignee=show_assignee on_toggle=on_toggle />
                </AnimatedRow>
            </For>
        </ul>
    }
}

/// A list of tasks with its active and done tabs; the empty tab offers the other one.
#[component]
pub fn TaskListPage(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] tasks: Signal<Vec<Task>>,
    show_assignee: bool,
    on_toggle_task: Callback<u32>,
    on_create_task: Callback<()>,
) -> impl IntoView {
    let scope = RwSignal::new(Scope::Active);
    let active_count = Memo::new(move |_| tasks.with(|all| count_in_scope(all, Scope::Active)));
    let done_count = Memo::new(move |_| tasks.with(|all| count_in_scope(all, Scope::Done)));
    let visible = Memo::new(move |_| {
        let current = scope.get();
        tasks.with(|all| tasks_in_scope(all, current))
    });
    let is_empty = move || visible.with(Vec::is_empty);
    let is_active_scope = move || scope.get() == Scope::Active;
    let shows_active_empty = move || is_empty() && is_active_scope();
    let shows_done_empty = move || is_empty() && !is_active_scope();
    let has_tasks = move || !is_empty();
    let meta = Signal::derive(move || count_label(active_count.get(), "open task", "open tasks"));
    let scope_value = Signal::derive(move || scope_value_of(scope.get()).to_string());
    let change_scope = move |value: String| {
        if let Some(next) = scope_of(&value) {
            scope.set(next);
        }
    };
    let show_done = move |_: MouseEvent| scope.set(Scope::Done);
    let show_active = move |_: MouseEvent| scope.set(Scope::Active);
    let create_task = move |_: MouseEvent| on_create_task.run(());
    view! {
        <PageToolbar title=title meta=meta>
            <Tabs value=scope_value on_value_change=change_scope>
                <TabsList variant=TabsListVariant::Segmented attr:aria-label="Tasks to show">
                    <TabsTab value="active">
                        "Active"
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {move || active_count.get()}
                        </span>
                    </TabsTab>
                    <TabsTab value="done">
                        "Done"
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {move || done_count.get()}
                        </span>
                    </TabsTab>
                </TabsList>
            </Tabs>
            <Button on_click=create_task>
                <PlusIcon />
                "New task"
            </Button>
        </PageToolbar>
        <PageBody>
            <Show when=shows_active_empty>
                <EmptyState
                    icon=CircleCheckIcon
                    title="Nothing left to do"
                    line="Every task on this list is done"
                >
                    <Button variant=ButtonVariant::Outline on_click=show_done>
                        "Show done tasks"
                    </Button>
                </EmptyState>
            </Show>
            <Show when=shows_done_empty>
                <EmptyState
                    icon=CircleIcon
                    title="No finished task yet"
                    line="Tasks you mark as done move here"
                >
                    <Button variant=ButtonVariant::Outline on_click=show_active>
                        "Show active tasks"
                    </Button>
                </EmptyState>
            </Show>
            <Show when=has_tasks>
                <TaskList visible=visible show_assignee=show_assignee on_toggle=on_toggle_task />
            </Show>
        </PageBody>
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

fn visible_notifications_of(
    notifications: &[Notification],
    scope: InboxScope,
) -> Vec<Notification> {
    if scope == InboxScope::Unread {
        return unread_of(notifications);
    }
    notifications.to_vec()
}

fn notification_key_of(notification: &Notification) -> &'static str {
    notification.id
}

fn notification_in(notifications: &[Notification], id: &str) -> Option<Notification> {
    let found = notifications.iter().find(|note| note.id == id);
    found.copied()
}

/// The row's notification as the list has it now, or as it last was once the list drops it
/// and the row leaves.
fn use_live_notification(
    visible: Memo<Vec<Notification>>,
    notification: Notification,
) -> Memo<Notification> {
    Memo::new(move |previous: Option<&Notification>| {
        let found = visible.with(|all| notification_in(all, notification.id));
        let kept = previous.copied().unwrap_or(notification);
        found.unwrap_or(kept)
    })
}

/// A notification: the unread dot, who did what, on what and when. A click reads it.
#[component]
fn NotificationRow(
    notification: Notification,
    visible: Memo<Vec<Notification>>,
    on_read: Callback<&'static str>,
) -> impl IntoView {
    let actor = person_of(notification.actor_id);
    let current = use_live_notification(visible, notification);
    let is_unread = move || current.get().is_unread;
    let action_text = format!(" {}", notification.action);
    let read_notification = move |_| on_read.run(notification.id);
    view! {
        <button type="button" on:click=read_notification class=NOTIFICATION_BUTTON>
            <span class="flex w-1.5 shrink-0 justify-center">
                <Show when=is_unread>
                    <span class="bg-primary size-1.5 rounded-full">
                        <span class="sr-only">"Unread"</span>
                    </span>
                </Show>
            </span>
            <PersonAvatar person=actor class=LARGE_ROW_AVATAR />
            <span class="min-w-0 flex-1">
                <span class="block truncate text-[13px]">
                    <span class="font-medium">{actor.name}</span>
                    {action_text}
                </span>
                <span class="text-muted-foreground block truncate text-xs">
                    {notification.subject}
                </span>
            </span>
            <span class="text-muted-foreground shrink-0 text-xs">{notification.time}</span>
        </button>
    }
}

/// The notifications of the scope, each opening into its place and closing when it leaves.
#[component]
fn NotificationList(
    visible: Memo<Vec<Notification>>,
    on_read: Callback<&'static str>,
) -> impl IntoView {
    let rows = use_presence_list(visible, notification_key_of, PresenceMode::Sync);
    view! {
        <ul class=LIST_SURFACE>
            <For each=move || rows.rows() key=|row| row.key let:row>
                <AnimatedRow presence=row.presence>
                    <NotificationRow notification=row.item visible=visible on_read=on_read />
                </AnimatedRow>
            </For>
        </ul>
    }
}

/// The inbox: unread notifications first, a click reads one, and all can be read at once.
#[component]
pub fn InboxPage(
    #[prop(into)] notifications: Signal<Vec<Notification>>,
    on_read: Callback<&'static str>,
    on_read_all: Callback<()>,
) -> impl IntoView {
    let scope = RwSignal::new(InboxScope::Unread);
    let unread_count = Memo::new(move |_| notifications.with(|all| unread_of(all).len()));
    let visible = Memo::new(move |_| {
        let current = scope.get();
        notifications.with(|all| visible_notifications_of(all, current))
    });
    let is_empty = move || visible.with(Vec::is_empty);
    let has_notifications = move || !is_empty();
    let has_no_unread = Signal::derive(move || unread_count.get() == 0);
    let meta = Signal::derive(move || count_label(unread_count.get(), "unread", "unread"));
    let scope_value = Signal::derive(move || inbox_scope_value_of(scope.get()).to_string());
    let change_scope = move |value: String| {
        if let Some(next) = inbox_scope_of(&value) {
            scope.set(next);
        }
    };
    let show_all = move |_: MouseEvent| scope.set(InboxScope::All);
    let read_all = move |_: MouseEvent| on_read_all.run(());
    view! {
        <PageToolbar title="Inbox" meta=meta>
            <Tabs value=scope_value on_value_change=change_scope>
                <TabsList variant=TabsListVariant::Segmented attr:aria-label="Notifications to show">
                    <TabsTab value="unread">"Unread"</TabsTab>
                    <TabsTab value="all">"All"</TabsTab>
                </TabsList>
            </Tabs>
            <Button variant=ButtonVariant::Outline disabled=has_no_unread on_click=read_all>
                "Mark all as read"
            </Button>
        </PageToolbar>
        <PageBody>
            <Show when=is_empty>
                <EmptyState
                    icon=InboxIcon
                    title="You are all caught up"
                    line="Earlier notifications stay under All"
                >
                    <Button variant=ButtonVariant::Outline on_click=show_all>
                        "Show all notifications"
                    </Button>
                </EmptyState>
            </Show>
            <Show when=has_notifications>
                <NotificationList visible=visible on_read=on_read />
            </Show>
        </PageBody>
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
fn ProjectRow(project: Project, tasks: Signal<Vec<Task>>) -> impl IntoView {
    let lead = person_of(project.lead_id);
    let project_id = project.id;
    let open_label = move || {
        let open_count = tasks.with(|all| open_count_of(all, &project_id));
        count_label(open_count, "open task", "open tasks")
    };
    view! {
        <div class="flex h-12 items-center gap-3 px-3">
            <span class="keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md">
                <FolderIcon class="size-4" />
            </span>
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{project.name}</span>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{open_label}</span>
            <span class="hidden w-36 shrink-0 items-center gap-2 sm:flex">
                <PersonAvatar person=lead class=ROW_AVATAR />
                <span class="text-muted-foreground truncate text-xs">{lead.name}</span>
            </span>
        </div>
    }
}

/// The projects with their open tasks and their lead; a new one opens at the end.
#[component]
pub fn ProjectsPage(
    #[prop(into)] projects: Signal<Vec<Project>>,
    #[prop(into)] tasks: Signal<Vec<Task>>,
    on_create_project: Callback<()>,
) -> impl IntoView {
    let meta = Signal::derive(move || {
        let count = projects.with(Vec::len);
        count_label(count, "project", "projects")
    });
    let rows = use_presence_list(projects, project_key_of, PresenceMode::Sync);
    let create_project = move |_: MouseEvent| on_create_project.run(());
    view! {
        <PageToolbar title="Projects" meta=meta>
            <Button on_click=create_project>
                <PlusIcon />
                "New project"
            </Button>
        </PageToolbar>
        <PageBody>
            <ul class=LIST_SURFACE>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <AnimatedRow presence=row.presence>
                        <ProjectRow project=row.item tasks=tasks />
                    </AnimatedRow>
                </For>
            </ul>
        </PageBody>
    }
}

fn member_row_of(person: &'static Person) -> impl IntoView + use<> {
    let is_current_user = person.id == CURRENT_USER_ID;
    let you_badge = is_current_user.then(|| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                "You"
            </Badge>
        }
    });
    view! {
        <li class="flex h-12 items-center gap-3 px-3">
            <PersonAvatar person=person class=LARGE_ROW_AVATAR />
            <span class="flex min-w-0 flex-1 items-center gap-2">
                <span class="truncate text-[13px] font-medium">{person.name}</span>
                {you_badge}
            </span>
            <span class="text-muted-foreground truncate text-xs">{person.role}</span>
        </li>
    }
}

/// The people of the workspace, the viewer marked.
#[component]
pub fn MembersPage(people: &'static [Person]) -> impl IntoView {
    let meta = count_label(people.len(), "member", "members");
    let rows = people.iter().map(member_row_of);
    let rows = rows.collect_view();
    view! {
        <PageToolbar title="Members" meta=meta />
        <PageBody>
            <ul class=LIST_SURFACE>{rows}</ul>
        </PageBody>
    }
}

/// A page of the team that has nothing to show yet.
#[component]
pub fn EmptyPageView(
    title: &'static str,
    #[prop(into)] meta: Signal<String>,
    icon: Icon,
    page: &'static EmptyPage,
) -> impl IntoView {
    view! {
        <PageToolbar title=title meta=meta />
        <PageBody>
            <EmptyState icon=icon title=page.title line=page.line />
        </PageBody>
    }
}
