use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT, RUNS, RunId, RunStatus};
use super::session::{Decision, RunLive, Runs};

/// Every word a run's status can show, as `Object.values(STATUS_WORD)`: the widest one holds the
/// width. A run here never fails, but the word stays so the width is React's.
const STATUS_WORDS: [&str; 5] = ["Queued", "Running", "Waiting on you", "Done", "Failed"];

const STATUS: &str = "flex shrink-0 items-center gap-1.5 text-xs transition-colors duration-200";

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
    }
}

fn dot_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "bg-muted-foreground/45",
        RunStatus::Running => "bg-info",
        RunStatus::Waiting => "bg-warning",
        RunStatus::Done => "bg-success",
    }
}

fn word_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "text-muted-foreground",
        RunStatus::Running => "text-foreground",
        RunStatus::Waiting => "text-warning-foreground",
        RunStatus::Done => "text-muted-foreground",
    }
}

/// Only a run that is really running breathes.
fn pulse_of(status: RunStatus) -> &'static str {
    if status == RunStatus::Running {
        return "animate-pulse";
    }
    ""
}

fn words_of(words: &[&str]) -> Vec<String> {
    let owned = words.iter().map(|word| word.to_string());
    owned.collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgentStatus {
    WaitingOnYou,
    Working,
    Idle,
}

const AGENT_WORDS: [&str; 3] = ["Waiting on you", "Working", "Idle"];

fn agent_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::WaitingOnYou => "Waiting on you",
        AgentStatus::Working => "Working",
        AgentStatus::Idle => "Idle",
    }
}

fn has_run_in(runs: &Runs, status: RunStatus) -> bool {
    let mut seeds = RUNS.iter();
    seeds.any(|seed| {
        let live = runs.of(seed.id);
        live.status == status
    })
}

fn agent_status_of(runs: &Runs) -> AgentStatus {
    let is_waiting = has_run_in(runs, RunStatus::Waiting);
    if is_waiting {
        return AgentStatus::WaitingOnYou;
    }
    let is_running = has_run_in(runs, RunStatus::Running);
    if is_running {
        return AgentStatus::Working;
    }
    AgentStatus::Idle
}

fn agent_dot_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::WaitingOnYou => "bg-warning",
        AgentStatus::Working => "bg-info",
        AgentStatus::Idle => "bg-success",
    }
}

fn agent_pulse_of(status: AgentStatus) -> &'static str {
    if status == AgentStatus::Working {
        return "animate-pulse";
    }
    ""
}

/// The note a run shows: none while it waits on the person, or when it has nothing to say.
fn shown_note_of(live: RunLive) -> Option<&'static str> {
    let is_waiting = live.status == RunStatus::Waiting;
    let has_note = !live.note.is_empty();
    let shows_note = has_note && !is_waiting;
    if !shows_note {
        return None;
    }
    Some(live.note)
}

/// One run of the agent: its title, its status, what it did, and the request it waits on with
/// the two answers.
#[component]
fn RunRow(
    id: RunId,
    title: &'static str,
    #[props(!optional)] request: Option<&'static str>,
    live: RunLive,
    is_allow_pressed: bool,
    on_decide: EventHandler<(RunId, Decision)>,
) -> Element {
    let is_waiting = live.status == RunStatus::Waiting;
    let shown_note = shown_note_of(live);
    let request_text = request.unwrap_or_default();
    let status_class = cn(&[STATUS, word_tone_of(live.status)]);
    let dot_class = cn(&[DOT, dot_tone_of(live.status), pulse_of(live.status)]);
    let allow_class = pressed_solid_of(is_allow_pressed);
    rsx! {
        div {
            "data-run": id.value(),
            tabindex: "-1",
            class: "flex flex-col gap-0.5 px-2 py-2 outline-none",
            p { class: "flex items-baseline gap-3",
                span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{title}" }
                span { class: status_class,
                    span { "aria-hidden": "true", class: dot_class }
                    WordRoll {
                        text: status_word_of(live.status),
                        labels: words_of(&STATUS_WORDS),
                    }
                }
            }
            for note in shown_note {
                p {
                    key: "{note}",
                    class: "text-muted-foreground text-xs transition-opacity duration-300 starting:opacity-0",
                    "{note}"
                }
            }
            if is_waiting {
                div { class: "flex flex-wrap items-center gap-2 pt-1.5",
                    span { class: "text-foreground/85 min-w-0 flex-1 text-xs", "{request_text}" }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        aria_label: "Allow: {request_text}",
                        onclick: move |_| on_decide.call((id, Decision::Approved)),
                        class: allow_class,
                        "Allow"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        aria_label: "Deny: {request_text}",
                        onclick: move |_| on_decide.call((id, Decision::Denied)),
                        "Deny"
                    }
                }
            }
        }
    }
}

/// The agent and its recent runs. A run that waits on the person asks them to allow or deny it.
#[component]
pub fn AgentRuns(
    runs: Runs,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<(RunId, Decision)>,
) -> Element {
    let title_id = use_id();
    let status = agent_status_of(&runs);
    let agent_dot_class = cn(&[DOT, agent_dot_of(status), agent_pulse_of(status)]);
    let is_allow_pressed = pressed == Some("allow");
    rsx! {
        section {
            "data-section": "agent",
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-center gap-2.5",
                MeshTile {
                    seed: AGENT.name,
                    color: series_color_of(AGENT.series),
                    size: MeshTileSize::Lg,
                }
                div { class: "flex min-w-0 flex-col leading-tight",
                    h2 {
                        id: "{title_id}",
                        class: "truncate text-sm font-medium",
                        "{AGENT.name}"
                    }
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        span { "aria-hidden": "true", class: agent_dot_class }
                        WordRoll {
                            text: agent_word_of(status),
                            labels: words_of(&AGENT_WORDS),
                        }
                    }
                }
            }
            AnimatedSize {
                ul { "aria-label": "Recent runs", class: "-mx-2 flex flex-col",
                    for seed in RUNS.iter() {
                        li { key: "{seed.title}",
                            RunRow {
                                id: seed.id,
                                title: seed.title,
                                request: seed.request,
                                live: runs.of(seed.id),
                                is_allow_pressed,
                                on_decide,
                            }
                        }
                    }
                }
            }
        }
    }
}
