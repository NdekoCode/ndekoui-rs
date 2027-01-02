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

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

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

const SIDEBAR_SHEET_BELOW_REM: f64 = 48.0;

const NEEDS_YOU: &str = "[data-needs-you]";

const SHEET_CLOSE: &str = "[data-sheet-close=\"navigation\"]";

const NAV_OPEN: &str = "[data-nav-open]";

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container_named("app", px(768.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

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

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn is_search_shortcut(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let has_modifier = modifiers.platform || modifiers.control;
    let key = html::key_of(&event);
    let key_text = key.to_string();
    let lower_key = key_text.to_lowercase();
    let is_k_key = lower_key == "k";
    is_k_key && has_modifier
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

fn review_in(behavior: &'static str) {
    review_script(behavior);
}

pub struct Application09 {
    key: Key,
}

component!(Application09);
ndekoui_gpui::default_new!(Application09);

#[allow(dead_code)]
impl Application09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let narrow = use_is_narrow(window, cx, SIDEBAR_SHEET_BELOW_REM);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let workspace_id = use_signal(window, cx, || WORKSPACES[0].id);
        let is_search_open = use_signal(window, cx, || false);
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
        let decide = {
            let session = session.clone();
            move |(request_id, decision): (RequestId, Decision)| {
                session.act(DashboardAction::Decided(request_id, decision));
                focus_later(NEEDS_YOU);
            }
        };
        let review = move |()| {
            let behavior = scroll_behavior_of(should_reduce_motion());
            review_in(behavior);
        };
        let show_requests = {
            let review = review.clone();
            let session = session.clone();
            move |()| {
                session.act(DashboardAction::Page(PageId::Overview));
                review(());
            }
        };
        let navigate = {
            let session = session.clone();
            move |next_id: PageId| {
                session.act(DashboardAction::Page(next_id));
                session.act(DashboardAction::Nav(false));
            }
        };
        let change_workspace = move |next_id: &'static str| workspace_id.set(next_id);
        let open_navigation = {
            let session = session.clone();
            move |()| {
                session.act(DashboardAction::Nav(true));
                focus_later(SHEET_CLOSE);
            }
        };
        let close_navigation = {
            let session = session.clone();
            move |()| {
                session.act(DashboardAction::Nav(false));
                focus_later(NAV_OPEN);
            }
        };
        let open_search_from_keys = {
            let is_search_open = is_search_open.clone();
            move |event: KeyDownEvent| {
                if !is_search_shortcut(&event) {
                    return;
                }
                prevent_default();
                is_search_open.toggle();
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container_named("app")
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .on_key_down(open_search_from_keys)
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .h(vh(100.0))
                            .min_h(rems(40.0))
                            .overflow_hidden()
                            .at_container_named("app", px(768.0), |look| look.p_2()),
                    )
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_h_0().min_w_0().flex_1())
                            .inert(page_inert.is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .w(rems(15.0))
                                            .flex_shrink_0()
                                            .pr_2()
                                            .at_container_named("app", px(768.0), |look| {
                                                look.block()
                                            }),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Sidebar")
                                    .when(!is_narrow, |parent| {
                                        parent.child(
                                            AppSidebar::new(
                                                WORKSPACES,
                                                workspace,
                                                NAV_GROUPS,
                                                state.page_id,
                                                counts,
                                                &CURRENT_PERSON,
                                            )
                                            .look(Look::new().h_full())
                                            .on_workspace_change(change_workspace)
                                            .on_navigate(navigate),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .look(main_look())
                                    .role(Role::Main)
                                    .child(
                                        TopBar::new(page, notifications)
                                            .workspace_name(workspace.name)
                                            .on_open_navigation(open_navigation)
                                            .on_open_search({
                                                let is_search_open = is_search_open.clone();
                                                move |()| is_search_open.set(true)
                                            })
                                            .on_read_notifications({
                                                let session = session.clone();
                                                move |()| session.act(DashboardAction::Read)
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().min_h_0().flex_1().overflow_y_scroll(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .container_named("page")
                                                            .mx_auto()
                                                            .flex()
                                                            .w_full()
                                                            .max_w(rems(72.0))
                                                            .flex_col()
                                                            .gap_4()
                                                            .px_4()
                                                            .py_5()
                                                            .at_container_named(
                                                                "app",
                                                                px(672.0),
                                                                |look| look.px_6(),
                                                            ),
                                                    )
                                                    .map(|parent| {
                                                        if let Some(empty) = empty_page {
                                                            return parent.child(EmptyPage::new(
                                                                page, empty,
                                                            ));
                                                        }
                                                        parent.children(
                                                            OverviewPage::new(state.clone())
                                                                .when_some(
                                                                    pressed,
                                                                    |parent, pressed| {
                                                                        parent.pressed(pressed)
                                                                    },
                                                                )
                                                                .workspace_name(workspace.name)
                                                                .can_replay(can_replay)
                                                                .on_replay({
                                                                    let session = session.clone();
                                                                    move |()| session.restart()
                                                                })
                                                                .on_review(review)
                                                                .on_decide(decide)
                                                                .roots(window, cx),
                                                        )
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(
                                Look::new()
                                    .at_container_named("app", px(768.0), |look| look.hidden()),
                            )
                            .name("navigation")
                            .label("Navigation")
                            .close_label("Close the navigation")
                            .side(InlineSheetSide::Start)
                            .is_open(is_sheet_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_2())
                            .on_close(close_navigation)
                            .when(is_narrow, |parent| {
                                parent.child(
                                    AppSidebar::new(
                                        WORKSPACES,
                                        workspace,
                                        NAV_GROUPS,
                                        state.page_id,
                                        counts,
                                        &CURRENT_PERSON,
                                    )
                                    .look(Look::new().flex_1())
                                    .on_workspace_change(change_workspace)
                                    .on_navigate(navigate),
                                )
                            }),
                    )
                    .child(
                        SearchPalette::new(NAV_GROUPS)
                            .open(is_search_open())
                            .can_review(can_review)
                            .on_open_change(move |open: bool| is_search_open.set(open))
                            .on_navigate(navigate)
                            .on_review(show_requests),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(session.probe())
            .child(narrow.probe())
    }
}

const NEEDS_YOU_GAP_PX: f64 = 16.0;

fn review_script(behavior: &str) {
    let glides = behavior == "smooth";
    page::start_on(NEEDS_YOU, NEEDS_YOU_GAP_PX, glides);
    page::focus_on(NEEDS_YOU);
}
