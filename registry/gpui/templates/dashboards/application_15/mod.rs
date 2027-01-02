pub mod account_graph;
pub mod agent_runs;
pub mod app_sidebar;
pub mod count_up;
pub mod data;
pub mod day_strip;
pub mod figure_band;
pub mod graph_engine;
pub mod graph_layouts;
pub mod graph_node;
pub mod lead_trend;
pub mod morph_path;
pub mod page_header;
pub mod pipeline_funnel;
pub mod roving;
pub mod session;
pub mod todo_list;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::account_graph::AccountGraph;
use self::agent_runs::AgentRuns;
use self::app_sidebar::AppSidebar;
use self::data::{RunId, SectionId};
use self::day_strip::DayStrip;
use self::figure_band::FigureBand;
use self::graph_layouts::LayoutId;
use self::lead_trend::LeadTrend;
use self::page_header::PageHeader;
use self::pipeline_funnel::PipelineFunnel;
use self::session::{
    CrmAction, Decision, LOOP_AFTER_MS, initial, open_task_count, reducer, resting, script,
};
use self::todo_list::TodoList;

const SHEET_BELOW_REM: f64 = 48.0;

const SHEET_CLOSE: &str = "[data-sheet-close=\"sections\"]";

const MENU_OPEN: &str = "[data-menu-open]";

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(768.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

const SCROLL_MARGIN_PX: f64 = 16.0;

fn scroll_to_section(id: SectionId, glides: bool) {
    let section = format!("[data-section=\"{}\"]", id.value());
    page::start_on(&section, SCROLL_MARGIN_PX, glides);
}

fn run_selector_of(id: RunId) -> String {
    format!("[data-run=\"{}\"]", id.value())
}

fn node_after(selected_id: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if selected_id == Some(id) {
        return None;
    }
    Some(id)
}

fn day_after(day_index: Option<usize>, index: usize) -> Option<usize> {
    if day_index == Some(index) {
        return None;
    }
    Some(index)
}

pub struct Application15 {
    key: Key,
}

component!(Application15);
ndekoui_gpui::default_new!(Application15);

#[allow(dead_code)]
impl Application15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let shell = use_is_narrow(window, cx, SHEET_BELOW_REM);
        let active_id = use_signal(window, cx, || SectionId::Overview);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_narrow = shell.is_narrow();
        let is_sheet_shown = is_narrow && state.is_sidebar_open;
        let can_replay = session.is_finished() && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.spoken);
        let open_count = open_task_count(&state);
        let selected_id = state.selected_id;
        let day_index = state.day_index;
        let page_inert = inert_of(is_sheet_shown);
        let open_sidebar = move |_: ()| {
            session.act(CrmAction::Sidebar(true));
            focus_later(SHEET_CLOSE);
        };
        let close_sidebar = move |_: ()| {
            session.act(CrmAction::Sidebar(false));
            focus_later(MENU_OPEN);
        };
        let navigate = {
            let close_sidebar = close_sidebar.clone();
            let is_sheet_shown = is_sheet_shown.clone();
            move |id: SectionId| {
                active_id.set(id);
                scroll_to_section(id, !should_reduce_motion());
                if is_sheet_shown {
                    close_sidebar(());
                }
            }
        };
        let change_layout = move |layout: LayoutId| session.act(CrmAction::LayoutSet(layout));
        let select_node = {
            let selected_id = selected_id.clone();
            move |id: &'static str| {
                let next = node_after(selected_id, id);
                session.act(CrmAction::NodeSelected(next));
            }
        };
        let clear_node = move |_: ()| session.act(CrmAction::NodeSelected(None));
        let select_day = {
            let day_index = day_index.clone();
            move |index: usize| {
                let next = day_after(day_index, index);
                session.act(CrmAction::DaySelected(next));
            }
        };
        let toggle_task = move |id: &'static str| session.act(CrmAction::TaskToggled(id));
        let decide = move |(id, decision): (RunId, Decision)| {
            session.act(CrmAction::Decided(id, decision));
            let selector = run_selector_of(id);
            focus_later(&selector);
        };
        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().sidebar)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .flex()
                                .h(vh(100.0))
                                .min_h(rems(40.0))
                                .overflow_hidden(),
                        )
                        .child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_w_0()
                                        .flex_1()
                                        .at_container(px(768.0), |look| look.p_2()),
                                )
                                .inert(page_inert.is_some())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .w_56()
                                                .flex_shrink_0()
                                                .pr_2()
                                                .at_container(px(768.0), |look| look.flex()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Sections")
                                        .when(!is_narrow, |parent| {
                                            parent.child(
                                                AppSidebar::new(active_id()).on_navigate(navigate),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .look(main_look())
                                        .role(Role::Main)
                                        .child(
                                            PageHeader::new()
                                                .can_replay(can_replay)
                                                .on_replay(move |_| session.restart())
                                                .on_open_menu(open_sidebar),
                                        )
                                        .child(
                                            html::tag()
                                                .data("crm-scroll", true)
                                                .look(
                                                    Look::new()
                                                        .container_named("page")
                                                        .min_h_0()
                                                        .flex_1()
                                                        .overflow_y_scroll(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .mx_auto()
                                                                .flex()
                                                                .w_full()
                                                                .max_w(rems(72.0))
                                                                .flex_col()
                                                                .gap_4()
                                                                .px_3()
                                                                .pt_1()
                                                                .pb_6()
                                                                .at_container_named(
                                                                    "page",
                                                                    px(768.0),
                                                                    |look| look.px_4(),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .grid()
                                                                        .gap_4()
                                                                        .at_container_named(
                                                                            "page",
                                                                            px(896.0),
                                                                            |look| {
                                                                                look.grid_columns(
                                                                                    &[
                                                                                        Track::Fr(
                                                                                            1.0,
                                                                                        ),
                                                                                        Track::Rem(
                                                                                            21.0,
                                                                                        ),
                                                                                    ],
                                                                                )
                                                                            },
                                                                        ),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .flex()
                                                                                .min_w_0()
                                                                                .flex_col()
                                                                                .gap_4(),
                                                                        )
                                                                        .child(
                                                                            FigureBand::new()
                                                                                .is_loaded(
                                                                                    state.is_loaded,
                                                                                ),
                                                                        )
                                                                        .child(
                                                                            AccountGraph::new(
                                                                                state.layout,
                                                                            )
                                                                            .selected_id(
                                                                                selected_id,
                                                                            )
                                                                            .pressed(
                                                                                session.pressed(),
                                                                            )
                                                                            .is_active(
                                                                                session
                                                                                    .is_in_view(),
                                                                            )
                                                                            .on_layout_change(
                                                                                change_layout,
                                                                            )
                                                                            .on_select(select_node)
                                                                            .on_clear(clear_node),
                                                                        ),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .flex()
                                                                                .min_w_0()
                                                                                .flex_col()
                                                                                .gap_4(),
                                                                        )
                                                                        .child(
                                                                            AgentRuns::new(
                                                                                state.runs,
                                                                            )
                                                                            .pressed(
                                                                                session.pressed(),
                                                                            )
                                                                            .on_decide(decide),
                                                                        )
                                                                        .child(
                                                                            TodoList::new(
                                                                                state
                                                                                    .task_ids
                                                                                    .clone(),
                                                                                state
                                                                                    .done_task_ids
                                                                                    .clone(),
                                                                            )
                                                                            .open_count(open_count)
                                                                            .pressed(
                                                                                session.pressed(),
                                                                            )
                                                                            .on_toggle(toggle_task),
                                                                        ),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .grid()
                                                                        .gap_4()
                                                                        .at_container_named(
                                                                            "page",
                                                                            px(672.0),
                                                                            |look| {
                                                                                look.grid_cols(2)
                                                                            },
                                                                        ),
                                                                )
                                                                .child(PipelineFunnel::new(
                                                                    state.stage_counts,
                                                                ))
                                                                .child(LeadTrend::new()),
                                                        )
                                                        .child(
                                                            DayStrip::new()
                                                                .day_index(day_index)
                                                                .pressed(session.pressed())
                                                                .on_select(select_day),
                                                        ),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                                .name("sections")
                                .label("Sections of the overview")
                                .close_label("Close the sections")
                                .side(InlineSheetSide::Start)
                                .is_open(is_sheet_shown)
                                .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                .on_close(close_sidebar)
                                .when(is_narrow, |parent| {
                                    parent.child(AppSidebar::new(active_id()).on_navigate(navigate))
                                }),
                        )
                        .child(LiveRegion::new().message(message.to_string())),
                )
                .child(session.probe())
                .child(shell.probe()),
        )
    }
}
