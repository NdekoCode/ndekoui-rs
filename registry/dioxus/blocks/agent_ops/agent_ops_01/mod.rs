pub mod data;
pub mod fleet;
pub mod needs_you;
pub mod session;
pub mod spend;
pub mod totals;

use dioxus::prelude::*;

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

/// The spend of each model in the period, ordered as `MODELS`.
fn spends_of(state: &OverviewState) -> Vec<f64> {
    let spends = MODELS.iter();
    let spends = spends.map(|model| spend_of(state, model.id));
    spends.collect()
}

/// An overview of a team's agents for one day: the requests that wait on a
/// person, the fleet with its sub-agents, and the spend by model.
#[component]
pub fn AgentOps01() -> Element {
    let session = use_session(session());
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
    let pick_period = move |value: String| {
        let picked = period_of(&value);
        session.act(OverviewAction::Period(picked));
    };
    let decide = move |(approval_id, decision): (ApprovalId, Decision)| {
        session.act(OverviewAction::Decided(approval_id, decision));
    };
    let toggle = move |id: AgentId| session.act(OverviewAction::Toggled(id));

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-5xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-2xl font-semibold text-balance", "Agents" }
                            p { class: "text-muted-foreground text-xs",
                                "{TEAM_NAME} · {agents_word} · Illustrative figures"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the day",
                        }
                        Segments {
                            value: state.period.value(),
                            segments: period_segments(),
                            on_value_change: pick_period,
                            label: "Period",
                            class: "w-36",
                        }
                    }

                    TotalsBand { totals, period: state.period }

                    div { class: "flex flex-col gap-4 @4xl:flex-row @4xl:items-start @4xl:gap-5",
                        div { class: "flex min-w-0 flex-1 flex-col gap-4 @4xl:gap-5",
                            NeedsYou {
                                pending: state.pending.clone(),
                                pressed,
                                on_decide: decide,
                            }
                            Fleet {
                                agents: state.agents,
                                running_count,
                                open_id: state.open_id,
                                pressed,
                                on_toggle: toggle,
                            }
                        }
                        div { class: "@4xl:w-80 @4xl:shrink-0",
                            SpendByModel {
                                period: state.period,
                                total: totals.spend_usd,
                                spends,
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
