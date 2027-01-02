pub mod data;
pub mod fleet;
pub mod needs_you;
pub mod session;
pub mod spend;
pub mod totals;

use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{AgentId, ApprovalId, MODELS, PERIODS, TEAM_NAME, main_agents, period_of};
use self::fleet::Fleet;
use self::needs_you::NeedsYou;
use self::session::{
    Decision, OverviewAction, OverviewState, running_count_of, session, spend_of, totals_of,
};
use self::spend::SpendByModel;
use self::totals::TotalsBand;

fn agents_word_of(count: usize) -> String {
    if count == 1 {
        return "1 agent".to_string();
    }
    format!("{count} agents")
}

fn waiting_line_of(waiting: usize) -> String {
    if waiting == 0 {
        return "Nothing waits on you".to_string();
    }
    if waiting == 1 {
        return "1 request waits on you".to_string();
    }
    format!("{waiting} requests wait on you")
}

fn period_segments() -> Vec<Segment> {
    let segments = PERIODS.iter();
    let segments = segments.map(|(period, label)| Segment::new(period.value(), *label));
    segments.collect()
}

fn spends_of(state: &OverviewState) -> Vec<f64> {
    let spends = MODELS.iter();
    let spends = spends.map(|model| spend_of(state, model.id));
    spends.collect()
}

pub struct AgentOps01 {
    key: Key,
}

component!(AgentOps01);
ndekoui_gpui::default_new!(AgentOps01);

#[allow(dead_code)]
impl AgentOps01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let totals = totals_of(&state);
        let running_count = running_count_of(&state);
        let agents_word = agents_word_of(main_agents().len());
        let waiting_line = waiting_line_of(totals.waiting);
        let message = spoken_unless(is_autoplaying, &waiting_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let spends = spends_of(&state);
        let pick_period = {
            let session = session.clone();
            move |value: String| {
                let picked = period_of(&value);
                session.act(OverviewAction::Period(picked));
            }
        };
        let decide = {
            let session = session.clone();
            move |(approval_id, decision): (ApprovalId, Decision)| {
                session.act(OverviewAction::Decided(approval_id, decision));
            }
        };
        let toggle = {
            let session = session.clone();
            move |id: AgentId| session.act(OverviewAction::Toggled(id))
        };

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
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
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.gap_5().p_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child("Agents"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(
                                                        format!(
                                                            "{TEAM_NAME} · {agents_word} · Illustrative figures"
                                                        ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay the day"),
                                    )
                                    .child(
                                        Segments::new()
                                            .look(Look::new().w(rems(9.0)))
                                            .value(state.period.value())
                                            .segments(period_segments())
                                            .on_value_change(pick_period)
                                            .label("Period"),
                                    ),
                            )
                            .child(TotalsBand::new(totals, state.period))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .at_container(
                                                px(896.0),
                                                |look| look.flex_row().items_start().gap_5(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_4()
                                                    .at_container(px(896.0), |look| look.gap_5()),
                                            )
                                            .child(
                                                NeedsYou::new(state.pending.clone())
                                                    .pressed(pressed)
                                                    .on_decide(decide),
                                            )
                                            .child(
                                                Fleet::new(state.agents)
                                                    .running_count(running_count)
                                                    .open_id(state.open_id)
                                                    .pressed(pressed)
                                                    .on_toggle(toggle),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .at_container(px(896.0), |look| look.w_80().flex_shrink_0()),
                                            )
                                            .child(
                                                SpendByModel::new(state.period, spends)
                                                    .total(totals.spend_usd),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
