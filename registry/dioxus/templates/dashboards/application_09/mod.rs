pub mod account_menu;
pub mod activity_feed;
pub mod activity_view;
pub mod app_sidebar;
pub mod data;
pub mod empty_page;
pub mod figures_band;
pub mod needs_you;
pub mod notification_menu;
pub mod overview_page;
pub mod page_header;
pub mod request_row;
pub mod search_palette;
pub mod session;
pub mod sidebar_parts;
pub mod top_bar;
pub mod usage_card;
pub mod workspace_switcher;

use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::app_sidebar::{AppSidebar, PageCounts};
use self::data::{
    CURRENT_PERSON, NAV_GROUPS, NavItem, PageId, RequestId, WORKSPACES, Workspace, empty_page_of,
};
use self::empty_page::EmptyPage;
use self::overview_page::OverviewPage;
use self::search_palette::SearchPalette;
use self::session::{DashboardAction, Decision, session};
use self::top_bar::TopBar;

/// The width of the `@3xl` container variant: under it the sidebar lives in a sheet.
const SIDEBAR_SHEET_BELOW_REM: f64 = 48.0;

const NEEDS_YOU: &str = "[data-needs-you]";

const SHEET_CLOSE: &str = "[data-sheet-close=\"navigation\"]";

const NAV_OPEN: &str = "[data-nav-open]";

const MAIN: &str = "bg-background @3xl/app:hairline-ring @3xl/app:ring-border flex min-w-0 flex-1 flex-col overflow-clip @3xl/app:rounded-xl @3xl/app:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Focuses what a selector finds in the block, once the page has drawn the change. It takes the
/// block's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// Scrolls the page of the block to the requests, 16px above them, then moves the focus there
/// without scrolling again, once the page has drawn the change. It takes the block's autoplay
/// mark and the scroll behaviour.
const REVIEW: &str = r#"
const [mark, behavior] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const scroller = root?.querySelector("main > .overflow-y-auto");
  const target = root?.querySelector("[data-needs-you]");
  if (!scroller || !target) {
    return;
  }
  const targetTop = target.getBoundingClientRect().top;
  const scrollerTop = scroller.getBoundingClientRect().top;
  const top = targetTop - scrollerTop + scroller.scrollTop - 16;
  scroller.scrollTo({ top, behavior });
  target.focus({ preventScroll: true });
});
"#;

fn nav_item_of(page_id: PageId) -> &'static NavItem {
    let groups = NAV_GROUPS.iter();
    let mut items = groups.flat_map(|group| group.items.iter());
    let found = items.find(|item| item.id == page_id);
    found.unwrap_or(&NAV_GROUPS[0].items[0])
}

fn workspace_of(workspace_id: &str) -> &'static Workspace {
    let mut workspaces = WORKSPACES.iter();
    let found = workspaces.find(|candidate| candidate.id == workspace_id);
    found.unwrap_or(&WORKSPACES[0])
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so a page
/// that is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn is_search_shortcut(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let has_modifier = modifiers.meta() || modifiers.ctrl();
    let key = event.key();
    let key_text = key.to_string();
    let lower_key = key_text.to_lowercase();
    let is_k_key = lower_key == "k";
    is_k_key && has_modifier
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// Scrolls the page of the block `mark` names to the requests.
fn review_in(mark: Option<String>, behavior: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(REVIEW);
    let _ = script.send((mark, behavior));
}

/// An overview of AI agents at work: what they ran today, the requests that wait on a person,
/// the latest activity and the month's spend, in an app shell with a sidebar, a top bar, a
/// search palette and notifications. The round plays on its own until a person takes over;
/// nothing calls a network.
#[component]
pub fn Application09() -> Element {
    let session = use_session(session());
    let narrow = use_is_narrow(SIDEBAR_SHEET_BELOW_REM);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut workspace_id = use_signal(|| WORKSPACES[0].id);
    let mut is_search_open = use_signal(|| false);
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let is_finished = session.is_finished();
    let is_narrow = narrow.is_narrow();
    let workspace = workspace_of(workspace_id());
    let page = nav_item_of(state.page_id);
    let empty_page = empty_page_of(state.page_id);
    let is_sheet_shown = is_narrow && state.is_nav_open;
    let page_inert = inert_of(is_sheet_shown);
    let can_replay = is_finished && !is_autoplaying;
    let said = spoken_unless(is_autoplaying, &state.spoken);
    let message = said.to_string();
    let counts = PageCounts {
        approvals: state.pending.len(),
    };
    let can_review = !state.pending.is_empty();
    let notifications = state.notifications.clone();
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        narrow.on_mounted(event);
    };
    // The answered request leaves, and with it the button that was pressed: the focus goes to
    // the card that holds the next one.
    let decide = move |(request_id, decision): (RequestId, Decision)| {
        session.act(DashboardAction::Decided(request_id, decision));
        focus_later(session.mark(), NEEDS_YOU);
    };
    let review = move |()| {
        let behavior = scroll_behavior_of(should_reduce_motion());
        review_in(session.mark(), behavior);
    };
    let show_requests = move |()| {
        session.act(DashboardAction::Page(PageId::Overview));
        review(());
    };
    let navigate = move |next_id: PageId| {
        session.act(DashboardAction::Page(next_id));
        session.act(DashboardAction::Nav(false));
    };
    let change_workspace = move |next_id: &'static str| workspace_id.set(next_id);
    let open_navigation = move |()| {
        session.act(DashboardAction::Nav(true));
        focus_later(session.mark(), SHEET_CLOSE);
    };
    let close_navigation = move |()| {
        session.act(DashboardAction::Nav(false));
        focus_later(session.mark(), NAV_OPEN);
    };
    let open_search_from_keys = move |event: KeyboardEvent| {
        if !is_search_shortcut(&event) {
            return;
        }
        event.prevent_default();
        is_search_open.toggle();
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: mount,
            onkeydown: open_search_from_keys,
            class: "bg-sidebar text-foreground @container/app min-h-dvh w-full",
            div { class: "relative flex h-dvh min-h-[40rem] overflow-hidden @3xl/app:p-2",
                div { inert: page_inert, class: "flex min-h-0 min-w-0 flex-1",
                    aside {
                        "aria-label": "Sidebar",
                        class: "hidden w-60 shrink-0 pe-2 @3xl/app:block",
                        if !is_narrow {
                            AppSidebar {
                                workspaces: WORKSPACES,
                                workspace,
                                groups: NAV_GROUPS,
                                active_page_id: state.page_id,
                                counts,
                                person: &CURRENT_PERSON,
                                class: "h-full",
                                on_workspace_change: change_workspace,
                                on_navigate: navigate,
                            }
                        }
                    }
                    main { class: MAIN,
                        TopBar {
                            workspace_name: workspace.name,
                            page,
                            notifications,
                            on_open_navigation: open_navigation,
                            on_open_search: move |()| is_search_open.set(true),
                            on_read_notifications: move |()| session.act(DashboardAction::Read),
                        }
                        div { class: "min-h-0 flex-1 overflow-y-auto",
                            div { class: "@container/page mx-auto flex w-full max-w-6xl flex-col gap-4 px-4 py-5 @2xl/app:px-6",
                                if let Some(empty) = empty_page {
                                    EmptyPage { item: page, page: empty }
                                } else {
                                    OverviewPage {
                                        state: state.clone(),
                                        pressed,
                                        workspace_name: workspace.name,
                                        can_replay,
                                        on_replay: move |()| session.restart(),
                                        on_review: review,
                                        on_decide: decide,
                                    }
                                }
                            }
                        }
                    }
                }
                InlineSheet {
                    name: "navigation",
                    label: "Navigation",
                    close_label: "Close the navigation",
                    side: InlineSheetSide::Start,
                    is_open: is_sheet_shown,
                    class: "@3xl/app:hidden",
                    panel_class: "bg-sidebar gap-1 p-2",
                    on_close: close_navigation,
                    if is_narrow {
                        AppSidebar {
                            workspaces: WORKSPACES,
                            workspace,
                            groups: NAV_GROUPS,
                            active_page_id: state.page_id,
                            counts,
                            person: &CURRENT_PERSON,
                            class: "flex-1",
                            on_workspace_change: change_workspace,
                            on_navigate: navigate,
                        }
                    }
                }
                SearchPalette {
                    open: is_search_open(),
                    groups: NAV_GROUPS,
                    can_review,
                    on_open_change: move |open: bool| is_search_open.set(open),
                    on_navigate: navigate,
                    on_review: show_requests,
                }
                LiveRegion { message }
            }
        }
    }
}
