pub mod account_menu;
pub mod app_sidebar;
pub mod channel_sections;
pub mod danger_zone;
pub mod data;
pub mod notifications_page;
pub mod profile_fields;
pub mod profile_page;
pub mod role_choice;
pub mod search_palette;
pub mod settings_kit;
pub mod sidebar_parts;
pub mod top_bar;
pub mod validation;
pub mod workspace_page;
pub mod workspace_switcher;

use dioxus::document::Eval;
use dioxus::prelude::*;

use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::AppSidebar;
use self::data::{
    CURRENT_USER_ID, NavItem, NotificationValues, PEOPLE, PageId, Person, ProfileValues,
    SETTINGS_GROUPS, WORKSPACE_FACTS, WORKSPACE_ID, Workspace, WorkspaceValues,
    initial_notifications, initial_profile, initial_workspace,
};
use self::notifications_page::NotificationsPage;
use self::profile_page::ProfilePage;
use self::search_palette::CommandPalette;
use self::top_bar::TopBar;
use self::workspace_page::WorkspacePage;

const SETTINGS_ANCESTOR: &str = "Settings";

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Sends a message for each ⌘K or Ctrl+K anywhere on the page, after keeping the browser's own
/// action from running, until it hears back. A script listens, since Dioxus desktop and mobile
/// run Rust outside the webview.
const FOLLOW_SHORTCUT: &str = r#"
const followShortcut = (event) => {
  const key = event.key.toLowerCase();
  const hasModifier = event.metaKey || event.ctrlKey;
  const isPaletteShortcut = key === "k" && hasModifier;
  if (!isPaletteShortcut) {
    return;
  }
  event.preventDefault();
  dioxus.send("palette");
};
document.addEventListener("keydown", followShortcut);
await dioxus.recv();
document.removeEventListener("keydown", followShortcut);
"#;

fn nav_item_of(page_id: PageId) -> &'static NavItem {
    let groups = SETTINGS_GROUPS.iter();
    let mut items = groups.flat_map(|group| group.items.iter());
    let found = items.find(|candidate| candidate.id == page_id);
    if let Some(item) = found {
        return item;
    }
    &SETTINGS_GROUPS[0].items[0]
}

fn person_of(person_id: &str) -> &'static Person {
    let found = PEOPLE.iter().find(|candidate| candidate.id == person_id);
    if let Some(person) = found {
        return person;
    }
    &PEOPLE[0]
}

fn workspace_of(values: &WorkspaceValues) -> Workspace {
    Workspace {
        id: WORKSPACE_ID,
        name: values.name.clone(),
        member_count: WORKSPACE_FACTS.members,
    }
}

/// Starts listening for the shortcut on the page.
fn follow_shortcut(mut script: CopyValue<Option<Eval>>, is_palette_open: Signal<bool>) {
    let running = document::eval(FOLLOW_SHORTCUT);
    script.set(Some(running));
    spawn(run_shortcut(running, is_palette_open));
}

/// Opens or closes the palette at each shortcut the script sends.
async fn run_shortcut(mut script: Eval, mut is_palette_open: Signal<bool>) {
    loop {
        let received = script.recv::<String>().await;
        if received.is_err() {
            return;
        }
        is_palette_open.toggle();
    }
}

/// Tells the script to stop listening.
fn stop_shortcut(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

/// Account and workspace settings in an app shell: a settings rail with the workspace, search
/// and the account menu, a sheet that holds it on small screens, and ⌘K for a palette of the
/// pages. The shell keeps what each page saves, so the sidebar shows the saved name, title and
/// photo, and a page opened again starts from what was saved.
#[component]
pub fn Application03() -> Element {
    let mut active_page_id = use_signal(|| PageId::Profile);
    let mut is_navigation_open = use_signal(|| false);
    let mut is_palette_open = use_signal(|| false);
    let mut profile = use_signal(initial_profile);
    let mut notifications = use_signal(initial_notifications);
    let mut workspace_values = use_signal(initial_workspace);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_shortcut(script, is_palette_open));
    use_drop(move || stop_shortcut(script));

    let navigate = use_callback(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
    });
    let open_search = use_callback(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });

    let current_page_id = active_page_id();
    let active_page = nav_item_of(current_page_id);
    let person = person_of(CURRENT_USER_ID);
    let saved_profile = profile();
    let saved_notifications = notifications();
    let saved_workspace = workspace_values();
    let workspace = workspace_of(&saved_workspace);
    let workspace_name = workspace.name.clone();
    let account_name = saved_profile.name.clone();
    let account_role = saved_profile.title.clone();
    let account_photo = saved_profile.photo.clone();
    let ancestor = Some(SETTINGS_ANCESTOR.to_string());
    rsx! {
        div { class: "bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2",
            aside {
                aria_label: "Sidebar",
                class: "hidden w-60 shrink-0 pr-2 md:block",
                AppSidebar {
                    workspace: workspace.clone(),
                    groups: SETTINGS_GROUPS,
                    active_page_id: current_page_id,
                    person,
                    name: account_name.clone(),
                    role: account_role.clone(),
                    photo: account_photo.clone(),
                    on_navigate: navigate,
                    on_open_search: open_search,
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
                        workspace,
                        groups: SETTINGS_GROUPS,
                        active_page_id: current_page_id,
                        person,
                        name: account_name,
                        role: account_role,
                        photo: account_photo,
                        on_navigate: navigate,
                        on_open_search: open_search,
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
                if current_page_id == PageId::Profile {
                    ProfilePage {
                        values: saved_profile,
                        workspace_name,
                        on_saved: move |values: ProfileValues| profile.set(values),
                    }
                }
                if current_page_id == PageId::Notifications {
                    NotificationsPage {
                        values: saved_notifications,
                        on_saved: move |values: NotificationValues| notifications.set(values),
                    }
                }
                if current_page_id == PageId::Workspace {
                    WorkspacePage {
                        values: saved_workspace,
                        on_saved: move |values: WorkspaceValues| workspace_values.set(values),
                    }
                }
            }
            CommandPalette {
                open: is_palette_open(),
                on_open_change: move |next: bool| is_palette_open.set(next),
                groups: SETTINGS_GROUPS,
                on_navigate: navigate,
            }
        }
    }
}
