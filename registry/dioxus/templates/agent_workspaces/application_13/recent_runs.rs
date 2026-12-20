use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    Timespan, elapsed_of, format_cost, format_duration, series_color_of,
};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{RunStatus, agent_of};
use super::session::{Decision, Run};

const STATUS_ORDER: [RunStatus; 5] = [
    RunStatus::Queued,
    RunStatus::Running,
    RunStatus::Waiting,
    RunStatus::Done,
    RunStatus::Failed,
];

const SECOND_MS: u64 = 1000;

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER
        .iter()
        .map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "bg-muted-foreground/45",
        RunStatus::Running => "bg-info",
        RunStatus::Waiting => "bg-warning",
        RunStatus::Done => "bg-success",
        RunStatus::Failed => "bg-destructive",
    }
}

fn word_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "text-muted-foreground",
        RunStatus::Running => "text-foreground",
        RunStatus::Waiting => "text-warning-foreground",
        RunStatus::Done => "text-muted-foreground",
        RunStatus::Failed => "text-destructive-ink",
    }
}

/// Only a run that is really running breathes.
fn pulse_of(status: RunStatus) -> &'static str {
    if status == RunStatus::Running {
        return "animate-pulse";
    }
    ""
}

fn timespan_of(run: &Run) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

/// A run that waits shows its request and its two answers. Any other run
/// shows the trace it kept, if it has one.
fn trace_of(run: &Run) -> Option<String> {
    if run.status == RunStatus::Waiting {
        return None;
    }
    run.note.clone()
}

fn run_id_of(run: &Run) -> String {
    run.id.clone()
}

/// A run on the start screen has been going for minutes: its clock ticks
/// once a second, and only this text draws again.
#[component]
fn RunningClock(run: Run) -> Element {
    let now = use_now(SECOND_MS, true);
    let timespan = timespan_of(&run);
    let elapsed = elapsed_of(timespan, now());
    let shown = format_duration(elapsed);
    rsx! {
        span { class: "w-14 tabular-nums", "{shown}" }
    }
}

/// How long a run has taken: nothing while it is queued, a ticking clock
/// while it runs, its whole length once it has ended.
#[component]
fn RunClock(run: Run) -> Element {
    if run.status == RunStatus::Queued {
        return rsx! {};
    }
    if run.status == RunStatus::Running {
        return rsx! {
            RunningClock { run }
        };
    }
    let timespan = timespan_of(&run);
    let end = timespan.ended_at.or(timespan.started_at);
    let elapsed = elapsed_of(timespan, end.unwrap_or_default());
    let shown = format_duration(elapsed);
    rsx! {
        span { class: "tabular-nums", "{shown}" }
    }
}

/// One run: its agent, its title and cost, its status and clock, the
/// request it waits on with its two answers, or the trace it kept.
#[component]
fn RunRow(
    run: Run,
    is_allow_pressed: bool,
    on_decide: EventHandler<(String, Decision)>,
) -> Element {
    let agent = agent_of(run.agent_id);
    let status = run.status;
    let is_waiting = status == RunStatus::Waiting;
    let has_cost = run.cost_usd > 0.0;
    let trace = trace_of(&run);
    let request = run.request.clone().unwrap_or_default();
    let word_class = cn(&[
        "flex items-center gap-1.5 transition-colors duration-200",
        word_tone_of(status),
    ]);
    let dot_class = cn(&[
        "size-1.5 shrink-0 rounded-full transition-colors duration-200",
        dot_tone_of(status),
        pulse_of(status),
    ]);
    let trace_line = trace.map(|text| {
        rsx! {
            p {
                key: "{text}",
                class: "text-muted-foreground text-xs transition-opacity duration-300 starting:opacity-0",
                "{text}"
            }
        }
    });
    let allow_id = run.id.clone();
    let deny_id = run.id.clone();
    rsx! {
        div {
            "data-run": "{run.id}",
            tabindex: "-1",
            class: "flex items-start gap-3 px-3 py-2.5 outline-none",
            MeshTile {
                seed: agent.name,
                color: series_color_of(agent.series),
                size: MeshTileSize::Lg,
            }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "flex items-baseline gap-3",
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        "{run.title}"
                    }
                    if has_cost {
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{format_cost(run.cost_usd)}"
                        }
                    }
                }
                p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs",
                    span { "{agent.name}" }
                    span { class: word_class,
                        span { aria_hidden: "true", class: dot_class }
                        WordRoll {
                            text: status_word_of(status),
                            labels: status_words(),
                        }
                    }
                    RunClock { run: run.clone() }
                }
                if is_waiting {
                    div { class: "flex flex-wrap items-center gap-2 pt-1.5",
                        span { class: "text-foreground/85 min-w-0 flex-1 text-xs", "{request}" }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            aria_label: "Allow: {request}",
                            onclick: move |_| on_decide.call((allow_id.clone(), Decision::Approved)),
                            class: pressed_solid_of(is_allow_pressed),
                            "Allow"
                        }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            aria_label: "Deny: {request}",
                            onclick: move |_| on_decide.call((deny_id.clone(), Decision::Denied)),
                            "Deny"
                        }
                    }
                }
                {trace_line}
            }
        }
    }
}

/// One run, arriving at the top with its height or leaving at the bottom.
#[component]
fn RunItem(
    run: Run,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_allow_pressed: bool,
    on_decide: EventHandler<(String, Decision)>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            RunRow { run, is_allow_pressed, on_decide }
        }
    }
}

/// A new run arrives at the top with its height and the oldest one leaves,
/// so the list keeps its length.
#[component]
pub fn RecentRuns(
    runs: Vec<Run>,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(String, Decision)>,
) -> Element {
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let is_allow_pressed = pressed == Some("allow");
    let list = use_presence_list(&runs, run_id_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section { aria_labelledby: "{title_id}", class: "flex flex-col gap-2",
            div { class: "flex items-center gap-2 px-1",
                h2 { id: "{title_id}", class: "text-[13px] font-medium", "Recent runs" }
                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
            }
            ul {
                "data-solid": "true",
                class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                for row in rows {
                    RunItem {
                        key: "{row.key}",
                        run: row.item,
                        presence: row.presence,
                        motion,
                        is_allow_pressed,
                        on_decide,
                    }
                }
            }
        }
    }
}
