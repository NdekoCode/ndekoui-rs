pub mod account_menu;
pub mod app_sidebar;
pub mod data;
pub mod page_views;
pub mod quick_create_menu;
pub mod search_palette;
pub mod settings_kit;
pub mod settings_pages;
pub mod sidebar_parts;
pub mod top_bar;
pub mod workspace_switcher;

use std::borrow::Cow;

use gpui::Role;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::{AppSidebar, PageCounts, SidebarMode, mode_of};
use self::data::{
    CURRENT_USER_ID, LABELS, NAV_GROUPS, NOTIFICATIONS, NavGroup, NavItem, Notification, PEOPLE,
    PRODUCT_TEAM, PROJECTS, PageId, Project, SETTINGS_GROUPS, STATUSES, TASKS, Task, WORKSPACES,
    Workspace, empty_page_of, initial_roles, person_of,
};
use self::page_views::{InboxPage, MembersPage, ProjectsPage, TaskListPage, empty_page_view};
use self::quick_create_menu::CreateKind;
use self::search_palette::CommandPalette;
use self::settings_pages::{SettingsState, SettingsView};
use self::top_bar::TopBar;

const FIRST_TASK_NUMBER: u32 = 100;

const SETTINGS_ANCESTOR: &str = "Settings";

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .md(|look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

const PALETTE_SHORTCUT: &str = "palette";

fn initial_settings() -> SettingsState {
    let user = person_of(CURRENT_USER_ID);
    SettingsState {
        full_name: user.name.to_string(),
        email: "amara@lattice.example".to_string(),
        title: user.role.to_string(),
        time_zone: "Africa/Lagos",
        week_start: "monday",
        remind_to_track: true,
        stop_when_idle: false,
        show_seconds: false,
        mail_assignments: true,
        mail_mentions: true,
        mail_weekly_summary: false,
        app_comments: true,
        app_status_changes: false,
        team_name: PRODUCT_TEAM.name.to_string(),
        team_key: "LAT".to_string(),
        visibility: "private",
        roles: initial_roles(),
        statuses: STATUSES.to_vec(),
        labels: LABELS.to_vec(),
    }
}

fn nav_item_of(page_id: PageId) -> &'static NavItem {
    let app_groups = NAV_GROUPS.iter();
    let all_groups = app_groups.chain(SETTINGS_GROUPS);
    let mut items = all_groups.flat_map(|group| group.items.iter());
    let found = items.find(|candidate| candidate.id == page_id);
    if let Some(item) = found {
        return item;
    }
    &NAV_GROUPS[0].items[0]
}

fn has_page(group: &NavGroup, page_id: PageId) -> bool {
    let mut items = group.items.iter();
    items.any(|item| item.id == page_id)
}

fn ancestor_of(page_id: PageId, workspace_name: &str, team_name: &str) -> Option<String> {
    let is_settings_page = mode_of(page_id) == SidebarMode::Settings;
    if is_settings_page {
        return Some(SETTINGS_ANCESTOR.to_string());
    }
    let mut groups = NAV_GROUPS.iter();
    let group = groups.find(|candidate| has_page(candidate, page_id))?;
    if group.team.is_some() {
        return Some(team_name.to_string());
    }
    let has_label = group.label.is_some();
    if has_label {
        return Some(workspace_name.to_string());
    }
    None
}

fn workspace_of(workspace_id: &str) -> &'static Workspace {
    let found = WORKSPACES
        .iter()
        .find(|candidate| candidate.id == workspace_id);
    if let Some(workspace) = found {
        return workspace;
    }
    &WORKSPACES[0]
}

fn task_number_of(task: &Task) -> u32 {
    task.number
}

fn draft_task_after(tasks: &[Task]) -> Task {
    let numbers = tasks.iter().map(task_number_of);
    let highest = numbers.fold(FIRST_TASK_NUMBER, u32::max);
    let next_number = highest + 1;
    Task {
        number: next_number,
        title: "Untitled task",
        project_id: "onboarding",
        assignee_id: CURRENT_USER_ID,
        due: "No date",
        is_done: false,
    }
}

fn draft_project_after(projects: &[Project]) -> Project {
    let draft_number = projects.len() + 1;
    let id = format!("project-{draft_number}");
    Project {
        id: Cow::Owned(id),
        name: "Untitled project",
        lead_id: CURRENT_USER_ID,
    }
}

fn tasks_of(tasks: &[Task], person_id: &str) -> Vec<Task> {
    let kept = tasks.iter().filter(|task| task.assignee_id == person_id);
    kept.copied().collect()
}

fn open_count_of(tasks: &[Task]) -> usize {
    let open_tasks = tasks.iter().filter(|task| !task.is_done);
    open_tasks.count()
}

fn unread_count_of(notifications: &[Notification]) -> usize {
    let unread = notifications.iter().filter(|note| note.is_unread);
    unread.count()
}

fn toggle_done(tasks: &mut [Task], number: u32) {
    for task in tasks.iter_mut() {
        if task.number == number {
            task.is_done = !task.is_done;
        }
    }
}

fn mark_read(notifications: &mut [Notification], notification_id: &str) {
    for note in notifications.iter_mut() {
        if note.id == notification_id {
            note.is_unread = false;
        }
    }
}

fn mark_all_read(notifications: &mut [Notification]) {
    for note in notifications.iter_mut() {
        note.is_unread = false;
    }
}

fn follow_shortcuts(
    script: CopyValue<Option<Script>>,
    is_palette_open: Signal<bool>,
    create_task: Callback<()>,
) {
    let running = follow_shortcuts_script();
    script.set(Some(running));
    spawn(run_shortcuts(running, is_palette_open, create_task));
}

async fn run_shortcuts(script: Script, is_palette_open: Signal<bool>, create_task: Callback<()>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(shortcut) = received else {
            return;
        };
        if shortcut == PALETTE_SHORTCUT {
            is_palette_open.toggle();
            continue;
        }
        create_task.call(());
    }
}

fn stop_shortcuts(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub struct AppShells03 {
    key: Key,
}

component!(AppShells03);
ndekoui_gpui::default_new!(AppShells03);

#[allow(dead_code)]
impl AppShells03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_page_id = use_signal(window, cx, || PageId::SettingsProfile);
        let last_app_page_id = use_signal(window, cx, || PageId::MyTasks);
        let workspace_id = use_signal(window, cx, || WORKSPACES[0].id);
        let is_navigation_open = use_signal(window, cx, || false);
        let is_palette_open = use_signal(window, cx, || false);
        let tasks = use_signal(window, cx, || TASKS.to_vec());
        let projects = use_signal(window, cx, || PROJECTS.to_vec());
        let notifications = use_signal(window, cx, || NOTIFICATIONS.to_vec());
        let settings = use_signal(window, cx, initial_settings);

        let create_task = use_callback(window, cx, {
            let active_page_id = active_page_id.clone();
            let last_app_page_id = last_app_page_id.clone();
            let tasks = tasks.clone();
            move |()| {
                tasks.with_mut(|current| {
                    let draft = draft_task_after(current);
                    current.insert(0, draft);
                });
                active_page_id.set(PageId::MyTasks);
                last_app_page_id.set(PageId::MyTasks);
            }
        });
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let create_task = create_task.clone();
            let is_palette_open = is_palette_open.clone();
            let script = script.clone();
            move || follow_shortcuts(script, is_palette_open, create_task.clone())
        });
        use_drop(window, cx, move || stop_shortcuts(script));

        let navigate = use_callback(window, cx, {
            let active_page_id = active_page_id.clone();
            let is_navigation_open = is_navigation_open.clone();
            let last_app_page_id = last_app_page_id.clone();
            move |page_id: PageId| {
                active_page_id.set(page_id);
                is_navigation_open.set(false);
                let is_app_page = mode_of(page_id) == SidebarMode::App;
                if is_app_page {
                    last_app_page_id.set(page_id);
                }
            }
        });
        let back_to_app = use_callback(window, cx, {
            let navigate = navigate.clone();
            move |()| {
                let page_id = *last_app_page_id.peek();
                navigate.call(page_id);
            }
        });
        let create = use_callback(window, cx, {
            let create_task = create_task.clone();
            let is_navigation_open = is_navigation_open.clone();
            let navigate = navigate.clone();
            let projects = projects.clone();
            move |kind: CreateKind| {
                is_navigation_open.set(false);
                if kind == CreateKind::Task {
                    create_task.call(());
                    return;
                }
                if kind == CreateKind::Project {
                    projects.with_mut(|current| {
                        let draft = draft_project_after(current);
                        current.push(draft);
                    });
                    navigate.call(PageId::Projects);
                    return;
                }
                navigate.call(PageId::SettingsTeamMembers);
            }
        });
        let open_search = use_callback(window, cx, {
            let is_navigation_open = is_navigation_open.clone();
            let is_palette_open = is_palette_open.clone();
            move |()| {
                is_navigation_open.set(false);
                is_palette_open.set(true);
            }
        });
        let change_workspace = use_callback(window, cx, {
            let workspace_id = workspace_id.clone();
            move |next: &'static str| workspace_id.set(next)
        });
        let toggle_task = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |number: u32| {
                tasks.with_mut(|current| toggle_done(current, number));
            }
        });

        let current_page_id = active_page_id();
        let mode = mode_of(current_page_id);
        let is_settings_page = mode == SidebarMode::Settings;
        let workspace = workspace_of(workspace_id());
        let team_name = settings.read().team_name.clone();
        let person_name = settings.read().full_name.clone();
        let person_role = settings.read().title.clone();
        let active_page = nav_item_of(current_page_id);
        let ancestor = ancestor_of(current_page_id, workspace.name, &team_name);
        let team_tasks_title = format!("{team_name} tasks");
        let team_meta = format!("{team_name} team");
        let all_tasks = tasks();
        let my_tasks = tasks_of(&all_tasks, CURRENT_USER_ID);
        let current_notifications = notifications();
        let counts = PageCounts {
            inbox: unread_count_of(&current_notifications),
            my_tasks: open_count_of(&my_tasks),
            team_tasks: open_count_of(&all_tasks),
        };
        let empty_page = empty_page_of(current_page_id);
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h_0()
                    .w_full()
                    .md(|look| look.p_2()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .w(rems(15.0))
                            .flex_shrink_0()
                            .pr_2()
                            .md(|look| look.block()),
                    )
                    .role(Role::Complementary)
                    .aria_label("Sidebar")
                    .child(
                        AppSidebar::new(mode, WORKSPACES, workspace, current_page_id, counts)
                            .on_workspace_change({
                                let change_workspace = change_workspace.clone();
                                move |event| change_workspace.call(event)
                            })
                            .team_name(team_name.clone())
                            .person_name(person_name.clone())
                            .person_role(person_role.clone())
                            .on_navigate({
                                let navigate = navigate.clone();
                                move |event| navigate.call(event)
                            })
                            .on_back_to_app({
                                let back_to_app = back_to_app.clone();
                                move |event| back_to_app.call(event)
                            })
                            .on_open_search({
                                let open_search = open_search.clone();
                                move |event| open_search.call(event)
                            })
                            .on_create({
                                let create = create.clone();
                                move |event| create.call(event)
                            }),
                    ),
            )
            .child(
                Sheet::new()
                    .open(is_navigation_open())
                    .on_open_change({
                        let is_navigation_open = is_navigation_open.clone();
                        move |next: bool| is_navigation_open.set(next)
                    })
                    .child(
                        SheetContent::new()
                            .look(Look::new().bg(theme().sidebar).w_72().gap_0().p_2())
                            .side(SheetSide::Left)
                            .show_close_button(false)
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().sr_only())
                                    .child("Navigation"),
                            )
                            .child(
                                AppSidebar::new(
                                    mode,
                                    WORKSPACES,
                                    workspace,
                                    current_page_id,
                                    counts,
                                )
                                .on_workspace_change(move |event| change_workspace.call(event))
                                .team_name(team_name.clone())
                                .person_name(person_name)
                                .person_role(person_role)
                                .on_navigate({
                                    let navigate = navigate.clone();
                                    move |event| navigate.call(event)
                                })
                                .on_back_to_app(move |event| back_to_app.call(event))
                                .on_open_search(move |event| open_search.call(event))
                                .on_create({
                                    let create = create.clone();
                                    move |event| create.call(event)
                                }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(main_look())
                    .role(Role::Main)
                    .child(
                        TopBar::new(active_page, PEOPLE)
                            .when_some(ancestor, |parent, ancestor| parent.ancestor(ancestor))
                            .on_open_navigation(move |()| is_navigation_open.set(true)),
                    )
                    .when(is_settings_page, |parent| {
                        parent.child(SettingsView::new(current_page_id, settings))
                    })
                    .when(current_page_id == PageId::Inbox, |parent| {
                        parent.children(
                            InboxPage::new(current_notifications)
                                .on_read({
                                    let notifications = notifications.clone();
                                    move |notification_id: &'static str| {
                                        notifications.with_mut(|current| {
                                            mark_read(current, notification_id)
                                        });
                                    }
                                })
                                .on_read_all(move |()| {
                                    notifications.with_mut(|current| mark_all_read(current));
                                })
                                .roots(window, cx),
                        )
                    })
                    .when(current_page_id == PageId::MyTasks, |parent| {
                        parent.children(
                            TaskListPage::new(my_tasks)
                                .title("My tasks")
                                .show_assignee(false)
                                .on_toggle_task({
                                    let toggle_task = toggle_task.clone();
                                    move |event| toggle_task.call(event)
                                })
                                .on_create_task({
                                    let create_task = create_task.clone();
                                    move |event| create_task.call(event)
                                })
                                .roots(window, cx),
                        )
                    })
                    .when(current_page_id == PageId::TeamTasks, |parent| {
                        parent.children(
                            TaskListPage::new(all_tasks)
                                .title(team_tasks_title)
                                .show_assignee(true)
                                .on_toggle_task(move |event| toggle_task.call(event))
                                .on_create_task({
                                    let create_task = create_task.clone();
                                    move |event| create_task.call(event)
                                })
                                .roots(window, cx),
                        )
                    })
                    .when(current_page_id == PageId::Projects, |parent| {
                        parent.children(
                            ProjectsPage::new(projects(), tasks())
                                .on_create_project(move |()| create.call(CreateKind::Project))
                                .roots(window, cx),
                        )
                    })
                    .when(current_page_id == PageId::Members, |parent| {
                        parent.children(MembersPage::new(PEOPLE).roots(window, cx))
                    })
                    .when_some(empty_page, |parent, page| {
                        parent.children(empty_page_view(
                            active_page.label,
                            team_meta,
                            active_page.icon,
                            page,
                        ))
                    }),
            )
            .child(
                CommandPalette::new(NAV_GROUPS)
                    .open(is_palette_open())
                    .on_open_change(move |next: bool| is_palette_open.set(next))
                    .team_name(team_name)
                    .on_navigate(move |event| navigate.call(event))
                    .on_create_task(move |event| create_task.call(event)),
            )
    }
}

pub(super) fn follow_shortcuts_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_palette = pressed.has_command() && pressed.is_letter("k");
            if is_palette {
                let _ = item.send("palette".to_string());
                return true;
            }
            let is_create = pressed.is_bare() && pressed.is_letter("c");
            let is_wanted = is_create && !pressed.is_typing;
            if is_wanted {
                let _ = item.send("create".to_string());
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
