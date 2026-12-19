use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, XIcon};
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{AgentStatus, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_COUNT, Agent, AgentId, ModelId, main_agents, model_of, sub_agents_of};
use super::session::{AgentLive, Decision};

/// Every status, in the order the words are listed.
const STATUS_ORDER: [AgentStatus; 5] = [
    AgentStatus::Idle,
    AgentStatus::Running,
    AgentStatus::Waiting,
    AgentStatus::Failed,
    AgentStatus::Done,
];

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STATUS_WORD: &str = "inline-flex items-center gap-1.5 text-xs transition-colors duration-200";

const STATUS_DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-200";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

const SUB_AGENT_ROW: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex items-start gap-2.5 rounded-lg px-2.5 py-2";

fn status_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Stopped",
        AgentStatus::Running => "Running",
        AgentStatus::Waiting => "Waiting on you",
        AgentStatus::Failed => "Failed",
        AgentStatus::Done => "Done",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "bg-muted-foreground/45",
        AgentStatus::Running => "bg-info",
        AgentStatus::Waiting => "bg-warning",
        AgentStatus::Failed => "bg-destructive",
        AgentStatus::Done => "bg-success",
    }
}

fn word_tone_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "text-muted-foreground",
        AgentStatus::Running => "text-foreground",
        AgentStatus::Waiting => "text-warning-foreground",
        AgentStatus::Failed => "text-destructive-ink",
        AgentStatus::Done => "text-muted-foreground",
    }
}

fn decision_word_of(decision: Decision) -> &'static str {
    match decision {
        Decision::Approved => "Approved by you",
        Decision::Denied => "Denied by you",
    }
}

/// Three decimals under a dollar, two above.
fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

fn is_live(status: AgentStatus) -> bool {
    let is_running = status == AgentStatus::Running;
    let is_waiting = status == AgentStatus::Waiting;
    is_running || is_waiting
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07] text-foreground";
    }
    ""
}

fn sub_agents_word_of(count: usize) -> String {
    if count == 1 {
        return "1 sub-agent".to_string();
    }
    format!("{count} sub-agents")
}

fn toggle_label_of(agent: &Agent, count: usize, is_open: bool) -> String {
    let sub_agents = sub_agents_word_of(count);
    if is_open {
        return format!("Hide the {sub_agents} of {}", agent.name);
    }
    format!("Show the {sub_agents} of {}", agent.name)
}

fn live_of(agents: &[AgentLive; AGENT_COUNT], id: AgentId) -> AgentLive {
    agents[id.index()]
}

/// Whether the demonstration presses the toggle of `id`.
fn is_toggle_pressed_of(pressed: Option<&'static str>, id: AgentId) -> bool {
    let toggle_control = format!("toggle-{}", id.value());
    pressed.is_some_and(|control| control == toggle_control)
}

#[component]
fn StatusWord(status: AgentStatus) -> Element {
    let word_class = cn(&[STATUS_WORD, word_tone_of(status)]);
    let dot_class = cn(&[STATUS_DOT, dot_tone_of(status)]);

    rsx! {
        span { class: word_class,
            span { "aria-hidden": "true", class: dot_class }
            WordRoll { text: status_word_of(status), labels: status_words() }
        }
    }
}

#[component]
fn ModelMark(model_id: ModelId) -> Element {
    let model = model_of(model_id);
    let color = series_color_of(model.series);
    let dot_style = format!("background-color:{color}");

    rsx! {
        span { class: "text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs",
            span {
                "aria-hidden": "true",
                style: dot_style,
                class: "size-2 shrink-0 rounded-full",
            }
            BrandTile { brand: model.brand, size: BrandTileSize::Sm }
            span { class: "truncate", "{model.name}" }
        }
    }
}

#[component]
fn DecisionTrace(decision: Decision) -> Element {
    let is_approved = decision == Decision::Approved;
    let word = decision_word_of(decision);

    rsx! {
        p { class: "text-muted-foreground flex items-center gap-1.5 text-xs transition-opacity duration-300 starting:opacity-0",
            if is_approved {
                CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
            }
            if !is_approved {
                XIcon { class: "text-destructive-ink size-3.5 shrink-0" }
            }
            "{word}"
        }
    }
}

#[component]
fn Figures(live: AgentLive) -> Element {
    let cost_format = cost_format_of(live.cost_usd);
    let is_running = is_live(live.status);

    rsx! {
        div { class: "flex shrink-0 flex-col items-end w-16",
            MotionNumber {
                value: live.cost_usd,
                format: cost_format,
                class: "text-[13px] leading-5 font-medium",
            }
            LiveDuration {
                item: live.timespan,
                is_running,
                class: "text-muted-foreground text-xs leading-5",
            }
        }
    }
}

#[component]
fn SubAgentRow(agent: &'static Agent, live: AgentLive) -> Element {
    rsx! {
        li { class: SUB_AGENT_ROW,
            MeshTile { seed: agent.name, class: "mt-px" }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "flex flex-wrap items-center gap-x-2",
                    span { class: "text-[13px] leading-5 font-medium", "{agent.name}" }
                    StatusWord { status: live.status }
                }
                p { class: "text-muted-foreground truncate text-xs leading-5", "{live.task}" }
            }
            Figures { live }
        }
    }
}

#[component]
fn FleetRow(
    agent: &'static Agent,
    agents: [AgentLive; AGENT_COUNT],
    is_open: bool,
    is_toggle_pressed: bool,
    on_toggle: EventHandler<AgentId>,
) -> Element {
    let panel_id = use_id();
    let live = live_of(&agents, agent.id);
    let sub_agents = sub_agents_of(agent.id);
    let sub_agent_count = sub_agents.len();
    let has_sub_agents = sub_agent_count > 0;
    let toggle_label = toggle_label_of(agent, sub_agent_count, is_open);
    let pressed_look = pressed_quiet_of(is_toggle_pressed);
    let toggle_class = cn(&["text-muted-foreground", pressed_look]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let sub_list_label = format!("Sub-agents of {}", agent.name);
    let agent_id = agent.id;

    rsx! {
        li { class: "flex flex-col px-2 py-2",
            div { class: "flex items-start gap-3",
                MeshTile { seed: agent.name, size: MeshTileSize::Lg }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p { class: "flex flex-wrap items-center gap-x-2.5",
                        span { class: "text-[13px] leading-5 font-medium", "{agent.name}" }
                        StatusWord { status: live.status }
                    }
                    p { class: "text-foreground/85 truncate text-xs leading-5", "{live.task}" }
                    if let Some(decision) = live.decision {
                        DecisionTrace { decision }
                    }
                    div { class: "pt-0.5 @2xl:hidden",
                        ModelMark { model_id: agent.model }
                    }
                }
                div { class: "hidden w-36 shrink-0 pt-0.5 @2xl:block",
                    ModelMark { model_id: agent.model }
                }
                Figures { live }
                span { class: "flex size-7 shrink-0 items-center justify-center",
                    if has_sub_agents {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_expanded: "{is_open}",
                            aria_controls: "{panel_id}",
                            aria_label: toggle_label,
                            onclick: move |_| on_toggle.call(agent_id),
                            class: toggle_class,
                            ChevronDownIcon { class: chevron_class }
                        }
                    }
                }
            }
            if has_sub_agents {
                Fold { open: is_open, id: panel_id.clone(), class: "ps-10",
                    ul {
                        aria_label: sub_list_label,
                        class: "flex flex-col gap-1 pt-2",
                        for sub_agent in sub_agents {
                            SubAgentRow {
                                key: "{sub_agent.id.value()}",
                                agent: sub_agent,
                                live: live_of(&agents, sub_agent.id),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Every main agent with its status, task, model, cost and time, each
/// with its sub-agents folded under it.
#[component]
pub fn Fleet(
    agents: [AgentLive; AGENT_COUNT],
    running_count: usize,
    #[props(!optional)] open_id: Option<AgentId>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_toggle: EventHandler<AgentId>,
) -> Element {
    let is_any_running = running_count > 0;
    let running_value = running_count as f64;

    rsx! {
        section { aria_label: "Fleet", class: CARD,
            header { class: "flex h-9 items-center gap-2 px-3",
                h2 { class: "text-sm font-medium", "Fleet" }
                span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    if is_any_running {
                        span {
                            "aria-hidden": "true",
                            class: "bg-info size-1.5 animate-pulse rounded-full",
                        }
                    }
                    MotionNumber { value: running_value }
                    "running"
                }
            }
            ul { class: "flex flex-col",
                for agent in main_agents() {
                    FleetRow {
                        key: "{agent.id.value()}",
                        agent,
                        agents,
                        is_open: open_id == Some(agent.id),
                        is_toggle_pressed: is_toggle_pressed_of(pressed, agent.id),
                        on_toggle,
                    }
                }
            }
        }
    }
}
