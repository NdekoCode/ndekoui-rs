pub mod account_menu;
pub mod app_sidebar;
pub mod chart_kit;
pub mod data;
pub mod day_bars;
pub mod duration_figure;
pub mod goal_card;
pub mod health_figures;
pub mod metric_strip;
pub mod overview_figures;
pub mod overview_page;
pub mod project_health_page;
pub mod project_ranking;
pub mod report_frame;
pub mod search_palette;
pub mod sidebar_parts;
pub mod top_bar;
pub mod trend_chart;
pub mod weekly_figures;
pub mod weekly_report_page;
pub mod workspace_switcher;
pub mod workstream_table;

use dioxus::document::Eval;
use dioxus::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::AppSidebar;
use self::data::{
    CURRENT_USER_ID, NAV_GROUPS, NavGroup, NavItem, PEOPLE, PageId, WORKSPACES, person_of,
};
use self::overview_page::OverviewPage;
use self::project_health_page::ProjectHealthPage;
use self::search_palette::CommandPalette;
use self::top_bar::TopBar;
use self::weekly_report_page::WeeklyReportPage;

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
    let groups = NAV_GROUPS.iter();
    let mut items = groups.flat_map(|group| group.items.iter());
    let found = items.find(|candidate| candidate.id == page_id);
    found.unwrap_or(&NAV_GROUPS[0].items[0])
}

fn has_page(group: &NavGroup, page_id: PageId) -> bool {
    let mut items = group.items.iter();
    items.any(|item| item.id == page_id)
}

fn ancestor_of(page_id: PageId, workspace_name: &'static str) -> Option<&'static str> {
    let mut groups = NAV_GROUPS.iter();
    let group = groups.find(|candidate| has_page(candidate, page_id))?;
    if let Some(team) = group.team {
        return Some(team.name);
    }
    let has_label = group.label.is_some();
    if has_label {
        return Some(workspace_name);
    }
    None
}

fn sidebar_content_class_of(is_hidden: bool) -> String {
    if is_hidden {
        return "h-full p-0 w-0".to_string();
    }
    "h-full p-0".to_string()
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

/// Team reports in an app shell: the overview of the workspace, the team's weekly report and
/// the health of a project, behind a sidebar on the window colour with search and an account
/// menu. ⌘K opens the palette of the reports.
#[component]
pub fn Application02() -> Element {
    let mut active_page_id = use_signal(|| PageId::Overview);
    let mut is_sidebar_hidden = use_signal(|| false);
    let mut is_navigation_open = use_signal(|| false);
    let mut is_palette_open = use_signal(|| false);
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
    // One workspace: choosing it keeps it.
    let keep_workspace = use_callback(|_: &'static str| ());
    let workspace = &WORKSPACES[0];
    let current_page_id = active_page_id();
    let active_page = nav_item_of(current_page_id);
    let ancestor = ancestor_of(current_page_id, workspace.name);
    let current_user = person_of(CURRENT_USER_ID);
    let is_hidden = is_sidebar_hidden();
    let content_class = sidebar_content_class_of(is_hidden);
    rsx! {
        div { class: "bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2",
            aside { aria_label: "Sidebar", class: "hidden shrink-0 md:block",
                AnimatedSize {
                    axis: SizeAxis::Width,
                    inert: is_hidden,
                    class: "m-0 h-full",
                    content_class,
                    div { class: "h-full w-60 pr-2",
                        AppSidebar {
                            workspaces: WORKSPACES,
                            workspace,
                            on_workspace_change: keep_workspace,
                            groups: NAV_GROUPS,
                            active_page_id: current_page_id,
                            person: current_user,
                            on_navigate: navigate,
                            on_open_search: open_search,
                            on_hide: move |()| is_sidebar_hidden.set(true),
                        }
                    }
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
                        workspaces: WORKSPACES,
                        workspace,
                        on_workspace_change: keep_workspace,
                        groups: NAV_GROUPS,
                        active_page_id: current_page_id,
                        person: current_user,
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
                    is_sidebar_hidden: is_hidden,
                    on_show_sidebar: move |()| is_sidebar_hidden.set(false),
                    on_open_navigation: move |()| is_navigation_open.set(true),
                }
                if current_page_id == PageId::Overview {
                    OverviewPage {}
                }
                if current_page_id == PageId::WeeklyReport {
                    WeeklyReportPage {}
                }
                if current_page_id == PageId::ProjectHealth {
                    ProjectHealthPage {}
                }
            }
            CommandPalette {
                open: is_palette_open(),
                on_open_change: move |next: bool| is_palette_open.set(next),
                groups: NAV_GROUPS,
                on_navigate: navigate,
            }
        }
    }
}
