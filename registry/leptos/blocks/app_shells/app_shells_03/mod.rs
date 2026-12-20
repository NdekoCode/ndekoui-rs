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

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement};

use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::{AppSidebar, PageCounts, SidebarMode, mode_of};
use self::data::{
    CURRENT_USER_ID, LABELS, NAV_GROUPS, NOTIFICATIONS, NavGroup, NavItem, Notification, PEOPLE,
    PRODUCT_TEAM, PROJECTS, PageId, Project, SETTINGS_GROUPS, STATUSES, TASKS, Task, WORKSPACES,
    Workspace, empty_page_of, initial_roles, person_of,
};
use self::page_views::{EmptyPageView, InboxPage, MembersPage, ProjectsPage, TaskListPage};
use self::quick_create_menu::CreateKind;
use self::search_palette::CommandPalette;
use self::settings_pages::{SettingsState, SettingsView};
use self::top_bar::TopBar;

const FIRST_TASK_NUMBER: u32 = 100;

const SETTINGS_ANCESTOR: &str = "Settings";

const FIELD_SELECTOR: &str = "input, textarea, select";

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

fn is_typing_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<HtmlElement>() else {
        return false;
    };
    let matched = element.matches(FIELD_SELECTOR);
    let is_field = matched.unwrap_or(false);
    is_field || element.is_content_editable()
}

/// Whether the key is ⌘K or Ctrl+K.
fn is_palette_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_k_key = lower_key == "k";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_k_key && has_modifier
}

/// Whether the key is a bare C, pressed outside a field.
fn is_create_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_c_key = lower_key == "c";
    let has_command = event.meta_key() || event.ctrl_key();
    let has_modifier = has_command || event.alt_key();
    let is_typing = is_typing_target(event.target());
    let is_bare_c = is_c_key && !has_modifier;
    is_bare_c && !is_typing
}

/// A workspace app whose settings live in the same shell: the sidebar swaps the app's pages for
/// the settings' pages with a way back, and the name, title and team name saved there show
/// across the sidebar, the top bar and the palette. ⌘K opens the command palette and C makes a
/// task.
#[component]
pub fn AppShells03() -> impl IntoView {
    let active_page_id = RwSignal::new(PageId::SettingsProfile);
    let last_app_page_id = RwSignal::new(PageId::MyTasks);
    let workspace_id = RwSignal::new(WORKSPACES[0].id);
    let is_navigation_open = RwSignal::new(false);
    let is_palette_open = RwSignal::new(false);
    let tasks = RwSignal::new(TASKS.to_vec());
    let projects = RwSignal::new(PROJECTS.to_vec());
    let notifications = RwSignal::new(NOTIFICATIONS.to_vec());
    let settings = RwSignal::new(initial_settings());

    let mode = Memo::new(move |_| mode_of(active_page_id.get()));
    let workspace = Signal::derive(move || workspace_of(workspace_id.get()));
    let team_name = Memo::new(move |_| settings.with(|state| state.team_name.clone()));
    let person_name = Memo::new(move |_| settings.with(|state| state.full_name.clone()));
    let person_role = Memo::new(move |_| settings.with(|state| state.title.clone()));
    let active_page = Signal::derive(move || nav_item_of(active_page_id.get()));
    let ancestor = Signal::derive(move || {
        let page_id = active_page_id.get();
        let workspace_name = workspace.get().name;
        let name = team_name.get();
        ancestor_of(page_id, workspace_name, &name)
    });
    let team_tasks_title = Signal::derive(move || {
        let name = team_name.get();
        format!("{name} tasks")
    });
    let team_meta = Signal::derive(move || {
        let name = team_name.get();
        format!("{name} team")
    });
    let my_tasks = Memo::new(move |_| tasks.with(|all| tasks_of(all, CURRENT_USER_ID)));
    let counts = Signal::derive(move || {
        let inbox = notifications.with(|all| unread_count_of(all));
        let my_open = my_tasks.with(|mine| open_count_of(mine));
        let team_open = tasks.with(|all| open_count_of(all));
        PageCounts {
            inbox,
            my_tasks: my_open,
            team_tasks: team_open,
        }
    });

    let create_task = Callback::new(move |()| {
        tasks.update(|current| {
            let draft = draft_task_after(current);
            current.insert(0, draft);
        });
        active_page_id.set(PageId::MyTasks);
        last_app_page_id.set(PageId::MyTasks);
    });

    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        let shortcuts = window_event_listener(ev::keydown, move |event| {
            if is_palette_shortcut(&event) {
                event.prevent_default();
                is_palette_open.update(|is_open| *is_open = !*is_open);
                return;
            }
            if is_create_shortcut(&event) {
                event.prevent_default();
                create_task.run(());
            }
        });
        on_cleanup(move || shortcuts.remove());
    });

    // An app page is remembered, so Back to app returns to it.
    let navigate = Callback::new(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
        let is_app_page = mode_of(page_id) == SidebarMode::App;
        if is_app_page {
            last_app_page_id.set(page_id);
        }
    });
    let back_to_app = Callback::new(move |()| {
        let page_id = last_app_page_id.get_untracked();
        navigate.run(page_id);
    });
    let create = Callback::new(move |kind: CreateKind| {
        is_navigation_open.set(false);
        if kind == CreateKind::Task {
            create_task.run(());
            return;
        }
        if kind == CreateKind::Project {
            projects.update(|current| {
                let draft = draft_project_after(current);
                current.push(draft);
            });
            navigate.run(PageId::Projects);
            return;
        }
        navigate.run(PageId::SettingsTeamMembers);
    });
    let create_project = Callback::new(move |()| create.run(CreateKind::Project));
    let open_search = Callback::new(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });
    let open_navigation = Callback::new(move |()| is_navigation_open.set(true));
    let change_navigation = Callback::new(move |next: bool| is_navigation_open.set(next));
    let change_palette = Callback::new(move |next: bool| is_palette_open.set(next));
    let change_workspace = Callback::new(move |next: &'static str| workspace_id.set(next));
    let toggle_task = Callback::new(move |number: u32| {
        tasks.update(|current| toggle_done(current, number));
    });
    let read_notification = Callback::new(move |notification_id: &'static str| {
        notifications.update(|current| mark_read(current, notification_id));
    });
    let read_all_notifications = Callback::new(move |()| {
        notifications.update(|current| mark_all_read(current));
    });

    let is_settings_page = move || mode.get() == SidebarMode::Settings;
    let empty_page = move || {
        let page_id = active_page_id.get();
        let page = empty_page_of(page_id)?;
        let item = nav_item_of(page_id);
        let page_view = view! {
            <EmptyPageView title=item.label meta=team_meta icon=item.icon page=page />
        };
        Some(page_view)
    };
    // The sidebar shows twice, beside the page and in the sheet of small screens.
    let app_sidebar = move || {
        view! {
            <AppSidebar
                mode=mode
                workspaces=WORKSPACES
                workspace=workspace
                on_workspace_change=change_workspace
                team_name=team_name
                active_page_id=active_page_id
                counts=counts
                person_name=person_name
                person_role=person_role
                on_navigate=navigate
                on_back_to_app=back_to_app
                on_open_search=open_search
                on_create=create
            />
        }
        .into_any()
    };

    let sidebar = view! {
        <aside aria-label="Sidebar" class="hidden w-60 shrink-0 pr-2 md:block">
            {app_sidebar()}
        </aside>
    }
    .into_any();
    let navigation_sheet = view! {
        <Sheet open=is_navigation_open on_open_change=change_navigation>
            <SheetContent
                side=SheetSide::Left
                show_close_button=false
                class="bg-sidebar w-72 gap-0 p-2"
            >
                <SheetTitle class="sr-only">"Navigation"</SheetTitle>
                {app_sidebar()}
            </SheetContent>
        </Sheet>
    }
    .into_any();
    let pages = view! {
        <Show when=is_settings_page>
            <SettingsView page_id=active_page_id settings=settings />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Inbox>
            <InboxPage
                notifications=notifications
                on_read=read_notification
                on_read_all=read_all_notifications
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::MyTasks>
            <TaskListPage
                title="My tasks"
                tasks=my_tasks
                show_assignee=false
                on_toggle_task=toggle_task
                on_create_task=create_task
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::TeamTasks>
            <TaskListPage
                title=team_tasks_title
                tasks=tasks
                show_assignee=true
                on_toggle_task=toggle_task
                on_create_task=create_task
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Projects>
            <ProjectsPage projects=projects tasks=tasks on_create_project=create_project />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Members>
            <MembersPage people=PEOPLE />
        </Show>
        {empty_page}
    }
    .into_any();
    view! {
        <div class="bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2">
            {sidebar}
            {navigation_sheet}
            <main class=MAIN>
                <TopBar
                    page=active_page
                    ancestor=ancestor
                    people=PEOPLE
                    on_open_navigation=open_navigation
                />
                {pages}
            </main>
            <CommandPalette
                open=is_palette_open
                on_open_change=change_palette
                groups=NAV_GROUPS
                team_name=team_name
                on_navigate=navigate
                on_create_task=create_task
            />
        </div>
    }
}
