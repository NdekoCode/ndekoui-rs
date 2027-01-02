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

use gpui::Role;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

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

fn sidebar_content_look_of(is_hidden: bool) -> Look {
    if is_hidden {
        return Look::new().h_full().p_0().w_0();
    }
    Look::new().h_full().p_0()
}

fn follow_shortcut(script: CopyValue<Option<Script>>, is_palette_open: Signal<bool>) {
    let running = follow_shortcut_script();
    script.set(Some(running));
    spawn(run_shortcut(running, is_palette_open));
}

async fn run_shortcut(script: Script, is_palette_open: Signal<bool>) {
    loop {
        let received = script.recv::<String>().await;
        if received.is_err() {
            return;
        }
        is_palette_open.toggle();
    }
}

fn stop_shortcut(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub struct Application02 {
    key: Key,
}

component!(Application02);
ndekoui_gpui::default_new!(Application02);

#[allow(dead_code)]
impl Application02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_page_id = use_signal(window, cx, || PageId::Overview);
        let is_sidebar_hidden = use_signal(window, cx, || false);
        let is_navigation_open = use_signal(window, cx, || false);
        let is_palette_open = use_signal(window, cx, || false);
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let is_palette_open = is_palette_open.clone();
            let script = script.clone();
            move || follow_shortcut(script, is_palette_open)
        });
        use_drop(window, cx, move || stop_shortcut(script));
        let navigate = use_callback(window, cx, {
            let active_page_id = active_page_id.clone();
            let is_navigation_open = is_navigation_open.clone();
            move |page_id: PageId| {
                active_page_id.set(page_id);
                is_navigation_open.set(false);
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
        let keep_workspace = use_callback(window, cx, |_: &'static str| ());
        let workspace = &WORKSPACES[0];
        let current_page_id = active_page_id();
        let active_page = nav_item_of(current_page_id);
        let ancestor = ancestor_of(current_page_id, workspace.name);
        let current_user = person_of(CURRENT_USER_ID);
        let is_hidden = is_sidebar_hidden();
        let content_look = sidebar_content_look_of(is_hidden);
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
                    .look(Look::new().hidden().flex_shrink_0().md(|look| look.block()))
                    .role(Role::Complementary)
                    .aria_label("Sidebar")
                    .child(
                        AnimatedSize::new()
                            .look(Look::new().m_0().h_full())
                            .axis(SizeAxis::Width)
                            .inert(is_hidden)
                            .content_look(content_look)
                            .child(
                                div().look(Look::new().h_full().w(rems(15.0)).pr_2()).child(
                                    AppSidebar::new(
                                        WORKSPACES,
                                        workspace,
                                        NAV_GROUPS,
                                        current_page_id,
                                        current_user,
                                    )
                                    .on_workspace_change({
                                        let keep_workspace = keep_workspace.clone();
                                        move |event| keep_workspace.call(event)
                                    })
                                    .on_navigate({
                                        let navigate = navigate.clone();
                                        move |event| navigate.call(event)
                                    })
                                    .on_open_search({
                                        let open_search = open_search.clone();
                                        move |event| open_search.call(event)
                                    })
                                    .on_hide({
                                        let is_sidebar_hidden = is_sidebar_hidden.clone();
                                        move |()| is_sidebar_hidden.set(true)
                                    }),
                                ),
                            ),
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
                                    WORKSPACES,
                                    workspace,
                                    NAV_GROUPS,
                                    current_page_id,
                                    current_user,
                                )
                                .on_workspace_change(move |event| keep_workspace.call(event))
                                .on_navigate({
                                    let navigate = navigate.clone();
                                    move |event| navigate.call(event)
                                })
                                .on_open_search(move |event| open_search.call(event)),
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
                            .is_sidebar_hidden(is_hidden)
                            .on_show_sidebar(move |()| is_sidebar_hidden.set(false))
                            .on_open_navigation(move |()| is_navigation_open.set(true)),
                    )
                    .when(current_page_id == PageId::Overview, |parent| {
                        parent.child(OverviewPage::new())
                    })
                    .when(current_page_id == PageId::WeeklyReport, |parent| {
                        parent.child(WeeklyReportPage::new())
                    })
                    .when(current_page_id == PageId::ProjectHealth, |parent| {
                        parent.child(ProjectHealthPage::new())
                    }),
            )
            .child(
                CommandPalette::new(NAV_GROUPS)
                    .open(is_palette_open())
                    .on_open_change(move |next: bool| is_palette_open.set(next))
                    .on_navigate(move |event| navigate.call(event)),
            )
    }
}

pub(super) fn follow_shortcut_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_wanted = pressed.has_command() && pressed.is_letter("k");
            if is_wanted {
                let _ = item.send("palette".to_string());
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
