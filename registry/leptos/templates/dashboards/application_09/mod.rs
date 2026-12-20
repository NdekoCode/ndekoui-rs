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

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FocusOptions, HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The room left above the requests when the page jumps to them.
const REVIEW_MARGIN_PX: f64 = 16.0;

const NEEDS_YOU: &str = "[data-needs-you]";

const SHEET_CLOSE: &str = "[data-sheet-close=\"navigation\"]";

const NAV_OPEN: &str = "[data-nav-open]";

const MAIN: &str = "bg-background @3xl/app:hairline-ring @3xl/app:ring-border flex min-w-0 flex-1 flex-col overflow-clip @3xl/app:rounded-xl @3xl/app:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn is_search_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_k_key = lower_key == "k";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_k_key && has_modifier
}

fn element_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let query = root.query_selector(selector);
    let found = query.ok()??;
    let element = found.dyn_into::<HtmlElement>();
    element.ok()
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(target) = element_in(root, selector) else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the page, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// Scrolls the page to the requests, a little above them, then moves the focus there without
/// scrolling again.
fn review_in(root: NodeRef<Div>, scroller: NodeRef<Div>, should_reduce_motion: bool) {
    let Some(scroller) = scroller.get_untracked() else {
        return;
    };
    let Some(target) = element_in(root, NEEDS_YOU) else {
        return;
    };
    let target_top = target.get_bounding_client_rect().top();
    let scroller_top = scroller.get_bounding_client_rect().top();
    let scrolled = f64::from(scroller.scroll_top());
    let offset = target_top - scroller_top + scrolled;
    let top = offset - REVIEW_MARGIN_PX;
    let options = ScrollToOptions::new();
    options.set_top(top);
    let behavior = scroll_behavior_of(should_reduce_motion);
    options.set_behavior(behavior);
    scroller.scroll_to_with_scroll_to_options(&options);
    let focus_options = FocusOptions::new();
    focus_options.set_prevent_scroll(true);
    let _ = target.focus_with_options(&focus_options);
}

/// An overview of AI agents at work: what they ran today, the requests that wait on a person,
/// the latest activity and the month's spend, in an app shell with a sidebar, a top bar, a
/// search palette and notifications. The round plays on its own until a person takes over;
/// nothing calls a network.
#[component]
pub fn Application09() -> impl IntoView {
    let config = session();
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let scroller_ref = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_narrow = use_is_narrow(node_ref, SIDEBAR_SHEET_BELOW_REM);
    let workspace_id = RwSignal::new(WORKSPACES[0].id);
    let is_search_open = RwSignal::new(false);
    let workspace = Signal::derive(move || workspace_of(workspace_id.get()));
    let workspace_name = Signal::derive(move || workspace.get().name);
    let page_id = Memo::new(move |_| state.with(|current| current.page_id));
    let page = Signal::derive(move || nav_item_of(page_id.get()));
    let notifications = Memo::new(move |_| state.with(|current| current.notifications.clone()));
    let pending_count = Memo::new(move |_| state.with(|current| current.pending.len()));
    let can_review = Signal::derive(move || pending_count.get() > 0);
    let counts = Signal::derive(move || PageCounts {
        approvals: pending_count.get(),
    });
    let is_sheet_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_nav_open);
        let is_sheet_width = is_narrow.get();
        is_sheet_width && is_open
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });

    // The answered request leaves, and with it the button that was pressed: the focus goes to
    // the card that holds the next one.
    let decide = Callback::new(move |(request_id, decision): (RequestId, Decision)| {
        act.run(DashboardAction::Decided(request_id, decision));
        focus_later(node_ref, NEEDS_YOU);
    });
    let review = Callback::new(move |()| {
        let reduce = should_reduce_motion.get_untracked();
        review_in(node_ref, scroller_ref, reduce);
    });
    let show_requests = Callback::new(move |()| {
        act.run(DashboardAction::Page(PageId::Overview));
        request_animation_frame(move || review.run(()));
    });
    let navigate = Callback::new(move |next_id: PageId| {
        act.run(DashboardAction::Page(next_id));
        act.run(DashboardAction::Nav(false));
    });
    let change_workspace = Callback::new(move |next_id: &'static str| workspace_id.set(next_id));
    let open_navigation = Callback::new(move |()| {
        act.run(DashboardAction::Nav(true));
        focus_later(node_ref, SHEET_CLOSE);
    });
    let close_navigation = Callback::new(move |()| {
        act.run(DashboardAction::Nav(false));
        focus_later(node_ref, NAV_OPEN);
    });
    let open_search = Callback::new(move |()| is_search_open.set(true));
    let change_search = Callback::new(move |open: bool| is_search_open.set(open));
    let read_notifications = Callback::new(move |()| act.run(DashboardAction::Read));
    let open_search_from_keys = move |event: ev::KeyboardEvent| {
        if !is_search_shortcut(&event) {
            return;
        }
        event.prevent_default();
        is_search_open.update(|is_open| *is_open = !*is_open);
    };

    let sidebar_of = move |class: &'static str| {
        view! {
            <AppSidebar
                workspaces=WORKSPACES
                workspace=workspace
                groups=NAV_GROUPS
                active_page_id=page_id
                counts=counts
                person=&CURRENT_PERSON
                class=class
                on_workspace_change=change_workspace
                on_navigate=navigate
            />
        }
    };
    let wide_sidebar = move || {
        let is_wide = !is_narrow.get();
        is_wide.then(|| sidebar_of("h-full"))
    };
    let sheet_sidebar = move || {
        let is_shown = is_narrow.get();
        is_shown.then(|| sidebar_of("flex-1"))
    };
    // Built inside the page's own view, so every card sees the page's context.
    let page_view = move || {
        let current = page_id.get();
        let Some(empty) = empty_page_of(current) else {
            return view! {
                <OverviewPage
                    state=state
                    pressed=pressed
                    workspace_name=workspace_name
                    can_replay=can_replay
                    on_replay=restart
                    on_review=review
                    on_decide=decide
                />
            }
            .into_any();
        };
        let item = nav_item_of(current);
        view! { <EmptyPage item=item page=empty /> }.into_any()
    };
    view! {
        <div
            node_ref=node_ref
            on:keydown=open_search_from_keys
            class="bg-sidebar text-foreground @container/app min-h-dvh w-full"
        >
            <div class="relative flex h-dvh min-h-[40rem] overflow-hidden @3xl/app:p-2">
                <div inert=move || is_sheet_shown.get() class="flex min-h-0 min-w-0 flex-1">
                    <aside aria-label="Sidebar" class="hidden w-60 shrink-0 pe-2 @3xl/app:block">
                        {wide_sidebar}
                    </aside>
                    <main class=MAIN>
                        <TopBar
                            workspace_name=workspace_name
                            page=page
                            notifications=notifications
                            on_open_navigation=open_navigation
                            on_open_search=open_search
                            on_read_notifications=read_notifications
                        />
                        <div node_ref=scroller_ref class="min-h-0 flex-1 overflow-y-auto">
                            <div class="@container/page mx-auto flex w-full max-w-6xl flex-col gap-4 px-4 py-5 @2xl/app:px-6">
                                {page_view}
                            </div>
                        </div>
                    </main>
                </div>
                <InlineSheet
                    name="navigation"
                    label="Navigation"
                    close_label="Close the navigation"
                    side=InlineSheetSide::Start
                    is_open=is_sheet_shown
                    class="@3xl/app:hidden"
                    panel_class="bg-sidebar gap-1 p-2"
                    on_close=close_navigation
                >
                    {sheet_sidebar}
                </InlineSheet>
                <SearchPalette
                    open=is_search_open
                    groups=NAV_GROUPS
                    can_review=can_review
                    on_open_change=change_search
                    on_navigate=navigate
                    on_review=show_requests
                />
                <LiveRegion message=message />
            </div>
        </div>
    }
}
