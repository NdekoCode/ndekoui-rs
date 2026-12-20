use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{
    AgentStatus, RunAgent, RunSnapshot, Timespan, elapsed_of, format_duration,
};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::live_duration::LiveDuration;

use super::agent_parts::{
    AgentTile, CostFigure, StatusDot, agent_status_word_of, agent_status_words,
};
use super::panel::Panel;

/// A page lets this many dots pulse at once. Past it, a running agent is
/// told by its colour and its word.
const MAX_PULSING: usize = 3;

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start transition-[background-color,opacity,scale] duration-150 outline-none focus-visible:ring-[3px]";

const NOT_STARTED: &str = "Not started";

fn is_running(agent: &&RunAgent) -> bool {
    agent.status == AgentStatus::Running
}

fn is_pulsing_in(run: &RunSnapshot, id: &str) -> bool {
    let running = run.agents.iter().filter(is_running);
    let mut pulsing = running.take(MAX_PULSING);
    pulsing.any(|agent| agent.id == id)
}

fn working_count_of(run: &RunSnapshot) -> usize {
    let working = run.agents.iter().filter(is_running);
    working.count()
}

fn row_tone_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn dim_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-40";
    }
    ""
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn task_of(agent: &RunAgent) -> String {
    let task = agent.task.as_deref();
    task.unwrap_or(NOT_STARTED).to_string()
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

fn is_pressed_row(pressed: Option<&str>, id: &str) -> bool {
    let press_name = format!("fleet-{id}");
    pressed == Some(press_name.as_str())
}

#[component]
fn AgentClock(status: AgentStatus, timespan: Timespan) -> Element {
    if status == AgentStatus::Running {
        return rsx! {
            LiveDuration { item: timespan, is_running: true, class: "w-10 text-end" }
        };
    }
    if status == AgentStatus::Done {
        let text = done_text_of(timespan);
        return rsx! {
            span { class: "w-10 text-end tabular-nums", "{text}" }
        };
    }
    rsx! {
        span { class: "w-10" }
    }
}

#[component]
fn FleetRow(
    agent: RunAgent,
    is_picked: bool,
    is_dimmed: bool,
    is_pulsing: bool,
    is_pressed: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let task = task_of(&agent);
    let role = agent.role.clone().unwrap_or_default();
    let word = agent_status_word_of(agent.status);
    let cost = agent.cost_usd.unwrap_or(0.0);
    let tone = row_tone_of(is_picked);
    let class = cn(&[ROW, tone, dim_of(is_dimmed), pressed_quiet_of(is_pressed)]);
    let picked_id = agent.id.clone();

    rsx! {
        li {
            button {
                r#type: "button",
                "aria-pressed": "{is_picked}",
                onclick: move |_| on_pick.call(picked_id.clone()),
                class,
                AgentTile { name: agent.name.clone(), series: agent.series }
                span { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    span { class: "flex min-w-0 items-baseline gap-1.5 text-[13px]",
                        span { class: "truncate font-medium", "{agent.name}" }
                        span { class: "text-muted-foreground hidden truncate text-xs @md:inline",
                            "{role}"
                        }
                    }
                    // Keyed by the task in React: a new task fades in.
                    for shown_task in [task] {
                        span {
                            key: "{shown_task}",
                            class: "text-muted-foreground truncate text-xs transition-opacity duration-300 starting:opacity-0",
                            "{shown_task}"
                        }
                    }
                }
                span { class: "flex shrink-0 flex-col items-end gap-0.5 text-xs",
                    span { class: "flex items-center gap-1.5",
                        StatusDot { status: agent.status, is_pulsing }
                        WordRoll { text: word, labels: agent_status_words() }
                    }
                    span { class: "text-muted-foreground flex items-center gap-1.5 tabular-nums",
                        AgentClock { status: agent.status, timespan: agent.timespan() }
                        CostFigure { usd: cost }
                    }
                }
            }
        }
    }
}

/// The agents of the run, what each does now, its time and its spend.
/// Picking one makes the monitor follow it.
#[component]
pub fn Fleet(
    run: RunSnapshot,
    #[props(!optional)] focus_agent_id: Option<String>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_focus_agent: EventHandler<String>,
    class: &'static str,
) -> Element {
    let agents = count_of(run.agents.len(), "agent", None);
    let working = working_count_of(&run);
    let panel_class = cn(&["@container", class]);
    let focus = focus_agent_id.as_deref();

    rsx! {
        Panel {
            panel: "fleet",
            title: "Fleet",
            class: panel_class,
            meta: rsx! {
                span { class: "text-muted-foreground text-xs tabular-nums", "{agents}, {working} at work" }
            },
            ul {
                "aria-label": "Agents of this run",
                class: "-mx-2 flex flex-col",
                for agent in run.agents.iter() {
                    FleetRow {
                        key: "{agent.id}",
                        agent: agent.clone(),
                        is_picked: focus == Some(agent.id.as_str()),
                        is_dimmed: is_dimmed_by(focus, &agent.id),
                        is_pulsing: is_pulsing_in(&run, &agent.id),
                        is_pressed: is_pressed_row(pressed, &agent.id),
                        on_pick: on_focus_agent,
                    }
                }
            }
        }
    }
}
