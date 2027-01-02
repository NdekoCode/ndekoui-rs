pub mod agent_parts;
pub mod approval_block;
pub mod board;
pub mod budget;
pub mod data;
pub mod fleet;
pub mod graph;
pub mod model;
pub mod monitor;
pub mod page_header;
pub mod panel;
pub mod session;
pub mod waterfall;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{
    ApprovalDecision, RunSnapshot, RunStatus, pending_approvals_of,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::board::Board;
use self::budget::Budget;
use self::data::{DECLINED_LINE, POSTED_LINE};
use self::fleet::Fleet;
use self::graph::Graph;
use self::monitor::Monitor;
use self::page_header::{PageHeader, SlimBar, is_condensed_at};
use self::session::{OpsAction, ScrollTarget, session};
use self::waterfall::Waterfall;

const SCROLL_MARGIN_PX: f64 = 64.0;

const PAGE_TOP: &str = "[data-operations-top]";

const FLEET: &str = "[data-panel=\"fleet\"]";

/// Two columns of panels, then three.
const TWO_COLUMNS_PX: f32 = 768.0;

const THREE_COLUMNS_PX: f32 = 1024.0;

fn panels_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(1)
        .gap_4()
        .at_container(px(TWO_COLUMNS_PX), |look| look.grid_cols(2))
        .at_container(px(THREE_COLUMNS_PX), |look| look.grid_cols(3))
}

/// A panel of the first column, once there are three.
fn side_look(row: i16) -> Look {
    Look::new().at_container(px(THREE_COLUMNS_PX), move |look| {
        look.row_start(row).col_start(1).col_end(2)
    })
}

/// A panel that takes the whole width of two columns, then the last two of three.
fn wide_look(row: i16) -> Look {
    Look::new()
        .at_container(px(TWO_COLUMNS_PX), |look| look.col_start(1).col_end(3))
        .at_container(px(THREE_COLUMNS_PX), move |look| {
            look.row_start(row).col_start(2).col_end(4)
        })
}

/// The fleet is as wide as the page on two columns, and narrow on three.
fn fleet_look() -> Look {
    Look::new()
        .at_container(px(TWO_COLUMNS_PX), |look| look.col_start(1).col_end(3))
        .at_container(px(THREE_COLUMNS_PX), |look| {
            look.row_start(3).col_start(1).col_end(2)
        })
}

fn scroll_to(target: ScrollTarget, glides: bool) {
    match target {
        ScrollTarget::Top => page::start_on(PAGE_TOP, 0.0, glides),
        ScrollTarget::Fleet => page::start_on(FLEET, SCROLL_MARGIN_PX, glides),
    }
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

fn announcement_of(run: &RunSnapshot) -> String {
    let pending = pending_approvals_of(run);
    if let Some(first) = pending.first() {
        return format!("{}. Allow or deny it", first.title);
    }
    if run.status == RunStatus::Done {
        return format!("The run is done. {POSTED_LINE}");
    }
    if run.status == RunStatus::Cancelled {
        return DECLINED_LINE.to_string();
    }
    String::new()
}

pub struct Application07 {
    key: Key,
}

component!(Application07);
ndekoui_gpui::default_new!(Application07);

#[allow(dead_code)]
impl Application07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_condensed = use_signal(window, cx, || false);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let can_replay = session.is_finished() && !is_autoplaying;
        let announcement = announcement_of(&state.run);
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let reduce = should_reduce_motion();
        use_reactive_effect(
            window,
            cx,
            (state.scroll_target, reduce),
            move |(target, reduce)| {
                scroll_to(target, !reduce);
            },
        );
        let decide = move |decision: ApprovalDecision| {
            session.act(OpsAction::Decided(decision));
            focus_later("[data-request]");
        };
        let pick_agent = move |id: String| {
            let current = session.state();
            let is_picked = current.focus_agent_id.as_deref() == Some(id.as_str());
            if is_picked {
                session.act(OpsAction::Focused(None));
                return;
            }
            session.act(OpsAction::Focused(Some(id)));
        };
        let review = move |()| focus_later("[data-approval]");
        let run = state.run;
        let focus = state.focus_agent_id;

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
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
                                .h(vh(100.0))
                                .min_h(rems(40.0))
                                .overflow_hidden(),
                        )
                        .child(
                            html::tag()
                                .look(Look::new().relative().h_full().overflow_y_scroll())
                                .data("operations-page", true)
                                .on_wheel(move |_| session.take_over())
                                .on_scroll(move |event| {
                                    let next = is_condensed_at(event.scroll_top());
                                    is_condensed.set(next);
                                })
                                .child(
                                    SlimBar::new(run.clone())
                                        .is_condensed(is_condensed())
                                        .can_replay(can_replay)
                                        .on_replay(move |()| session.restart()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .mx_auto()
                                                .flex()
                                                .w_full()
                                                .max_w(rems(90.0))
                                                .flex_col()
                                                .gap_5()
                                                .px_3()
                                                .pb_8()
                                                .at_container(px(576.0), |look| look.px_5()),
                                        )
                                        .child(
                                            PageHeader::new(run.clone())
                                                .can_replay(can_replay)
                                                .on_replay(move |()| session.restart()),
                                        )
                                        .child(
                                            div()
                                                .look(panels_look())
                                                .child(
                                                    Monitor::new(run.clone())
                                                        .look(side_look(1))
                                                        .focus_agent_id(focus.clone())
                                                        .pressed(pressed)
                                                        .on_decide(decide),
                                                )
                                                .child(
                                                    Budget::new(run.clone())
                                                        .look(side_look(2))
                                                        .focus_agent_id(focus.clone()),
                                                )
                                                .child(
                                                    Graph::new(run.clone())
                                                        .look(wide_look(1))
                                                        .focus_agent_id(focus.clone())
                                                        .on_focus_agent(pick_agent),
                                                )
                                                .child(
                                                    Fleet::new(run.clone())
                                                        .look(fleet_look())
                                                        .focus_agent_id(focus.clone())
                                                        .pressed(pressed)
                                                        .on_focus_agent(pick_agent),
                                                )
                                                .child(
                                                    Waterfall::new(run.clone())
                                                        .look(wide_look(2))
                                                        .focus_agent_id(focus.clone()),
                                                )
                                                .child(
                                                    Board::new(run.clone())
                                                        .look(wide_look(3))
                                                        .focus_agent_id(focus.clone())
                                                        .on_review(review),
                                                ),
                                        ),
                                ),
                        )
                        .child(LiveRegion::new().message(message)),
                )
                .child(session.probe()),
        )
    }
}
