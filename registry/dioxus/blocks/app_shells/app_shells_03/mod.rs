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

use dioxus::document::Eval;
use dioxus::prelude::*;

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

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// What the script sends for ⌘K or Ctrl+K.
const PALETTE_SHORTCUT: &str = "palette";

/// Sends `palette` for each ⌘K or Ctrl+K and `create` for each bare C pressed outside a field,
/// anywhere on the page, after keeping the browser's own action from running, until it hears
/// back. A script listens, since Dioxus desktop and mobile run Rust outside the webview.
const FOLLOW_SHORTCUTS: &str = r#"
const isTypingTarget = (target) => {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const isField = target.matches("input, textarea, select");
  return isField || target.isContentEditable;
};
const followShortcut = (event) => {
  const key = event.key.toLowerCase();
  const hasCommand = event.metaKey || event.ctrlKey;
  const isPaletteShortcut = key === "k" && hasCommand;
  if (isPaletteShortcut) {
    event.preventDefault();
    dioxus.send("palette");
    return;
  }
  const hasModifier = hasCommand || event.altKey;
  const isBareC = key === "c" && !hasModifier;
  const isTyping = isTypingTarget(event.target);
  const isCreateShortcut = isBareC && !isTyping;
  if (!isCreateShortcut) {
    return;
  }
  event.preventDefault();
  dioxus.send("create");
};
document.addEventListener("keydown", followShortcut);
await dioxus.recv();
document.removeEventListener("keydown", followShortcut);
"#;

/// The settings the demo opens with, for the signed-in person and the product team.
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

/// The sidebar item of a page, among the app's pages and the settings'.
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

/// Where the page sits: Settings, the team, or the workspace.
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

/// Starts listening for the shortcuts on the page.
fn follow_shortcuts(
    mut script: CopyValue<Option<Eval>>,
    is_palette_open: Signal<bool>,
    create_task: Callback<()>,
) {
    let running = document::eval(FOLLOW_SHORTCUTS);
    script.set(Some(running));
    spawn(run_shortcuts(running, is_palette_open, create_task));
}

/// Opens or closes the palette, or makes a task, at each shortcut the script sends.
async fn run_shortcuts(
    mut script: Eval,
    mut is_palette_open: Signal<bool>,
    create_task: Callback<()>,
) {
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

/// Tells the script to stop listening.
fn stop_shortcuts(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

/// A workspace app whose settings live in the same shell: the sidebar swaps the app's pages for
/// the settings' pages with a way back, and the name, title and team name saved there show
/// across the sidebar, the top bar and the palette. ⌘K opens the command palette and C makes a
/// task.
#[component]
pub fn AppShells03() -> Element {
    let mut active_page_id = use_signal(|| PageId::SettingsProfile);
    let mut last_app_page_id = use_signal(|| PageId::MyTasks);
    let mut workspace_id = use_signal(|| WORKSPACES[0].id);
    let mut is_navigation_open = use_signal(|| false);
    let mut is_palette_open = use_signal(|| false);
    let mut tasks = use_signal(|| TASKS.to_vec());
    let mut projects = use_signal(|| PROJECTS.to_vec());
    let mut notifications = use_signal(|| NOTIFICATIONS.to_vec());
    let settings = use_signal(initial_settings);

    let create_task = use_callback(move |()| {
        tasks.with_mut(|current| {
            let draft = draft_task_after(current);
            current.insert(0, draft);
        });
        active_page_id.set(PageId::MyTasks);
        last_app_page_id.set(PageId::MyTasks);
    });
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_shortcuts(script, is_palette_open, create_task));
    use_drop(move || stop_shortcuts(script));

    // An app page is remembered, so Back to app returns to it.
    let navigate = use_callback(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
        let is_app_page = mode_of(page_id) == SidebarMode::App;
        if is_app_page {
            last_app_page_id.set(page_id);
        }
    });
    let back_to_app = use_callback(move |()| {
        let page_id = *last_app_page_id.peek();
        navigate.call(page_id);
    });
    let create = use_callback(move |kind: CreateKind| {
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
    });
    let open_search = use_callback(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });
    let change_workspace = use_callback(move |next: &'static str| workspace_id.set(next));
    let toggle_task = use_callback(move |number: u32| {
        tasks.with_mut(|current| toggle_done(current, number));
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
    rsx! {
        div { class: "bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2",
            aside {
                aria_label: "Sidebar",
                class: "hidden w-60 shrink-0 pr-2 md:block",
                AppSidebar {
                    mode,
                    workspaces: WORKSPACES,
                    workspace,
                    on_workspace_change: change_workspace,
                    team_name: team_name.clone(),
                    active_page_id: current_page_id,
                    counts,
                    person_name: person_name.clone(),
                    person_role: person_role.clone(),
                    on_navigate: navigate,
                    on_back_to_app: back_to_app,
                    on_open_search: open_search,
                    on_create: create,
                }
            }
            Sheet {
                open: is_navigation_open(),
                on_open_change: move |next: bool| is_navigation_open.set(next),
                SheetContent {
                    side: SheetSide::Left,
                    show_close_button: false,
                    class: "bg-sidebar w-72 gap-0 p-2",
                    SheetTitle { class: "sr-only", "Navigation" }
                    AppSidebar {
                        mode,
                        workspaces: WORKSPACES,
                        workspace,
                        on_workspace_change: change_workspace,
                        team_name: team_name.clone(),
                        active_page_id: current_page_id,
                        counts,
                        person_name,
                        person_role,
                        on_navigate: navigate,
                        on_back_to_app: back_to_app,
                        on_open_search: open_search,
                        on_create: create,
                    }
                }
            }
            main { class: MAIN,
                TopBar {
                    page: active_page,
                    ancestor,
                    people: PEOPLE,
                    on_open_navigation: move |()| is_navigation_open.set(true),
                }
                if is_settings_page {
                    SettingsView { page_id: current_page_id, settings }
                }
                if current_page_id == PageId::Inbox {
                    InboxPage {
                        notifications: current_notifications,
                        on_read: move |notification_id: &'static str| {
                            notifications.with_mut(|current| mark_read(current, notification_id));
                        },
                        on_read_all: move |()| {
                            notifications.with_mut(|current| mark_all_read(current));
                        },
                    }
                }
                if current_page_id == PageId::MyTasks {
                    TaskListPage {
                        title: "My tasks",
                        tasks: my_tasks,
                        show_assignee: false,
                        on_toggle_task: toggle_task,
                        on_create_task: create_task,
                    }
                }
                if current_page_id == PageId::TeamTasks {
                    TaskListPage {
                        title: team_tasks_title,
                        tasks: all_tasks,
                        show_assignee: true,
                        on_toggle_task: toggle_task,
                        on_create_task: create_task,
                    }
                }
                if current_page_id == PageId::Projects {
                    ProjectsPage {
                        projects: projects(),
                        tasks: tasks(),
                        on_create_project: move |()| create.call(CreateKind::Project),
                    }
                }
                if current_page_id == PageId::Members {
                    MembersPage { people: PEOPLE }
                }
                if let Some(page) = empty_page {
                    {empty_page_view(active_page.label, team_meta, active_page.icon, page)}
                }
            }
            CommandPalette {
                open: is_palette_open(),
                on_open_change: move |next: bool| is_palette_open.set(next),
                groups: NAV_GROUPS,
                team_name,
                on_navigate: navigate,
                on_create_task: create_task,
            }
        }
    }
}
