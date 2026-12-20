use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{
    AgentStatus, ApprovalDecision, PlanStep, RunAgent, RunSnapshot, RunStatus, StepStatus,
    Timespan, elapsed_of, format_duration,
};
use crate::components::lib::hatch::{HATCH_STRENGTH, hatch_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::wash::Wash;

use super::agent_parts::{
    AgentTile, CostFigure, StatusDot, agent_status_word_of, agent_status_words,
};
use super::approval_block::ApprovalBlock;
use super::data::plan_seed_of;
use super::model::{is_agent_waiting, monitored_agent_of};
use super::panel::Panel;

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

const SEGMENT: &str = "bg-foreground/10 relative h-1.5 min-w-0 flex-1 overflow-hidden rounded-full";

const FILL: &str =
    "origin-left scale-x-100 transition-[scale,background-color] ease-linear starting:scale-x-0";

const NO_TASK: &str = "Waiting for its turn";

/// What fills a segment of the time strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillKind {
    Waiting,
    Skipped,
    Fill,
}

impl FillKind {
    const fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Skipped => "skipped",
            Self::Fill => "fill",
        }
    }
}

/// The wash only says what is live: a run at rest has none.
fn wash_hue_of(status: RunStatus) -> Option<&'static str> {
    match status {
        RunStatus::Running => Some("var(--info)"),
        RunStatus::Waiting => Some("var(--warning)"),
        RunStatus::Done => Some("var(--success)"),
        _ => None,
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn is_owned_by(step: &PlanStep, agent: &RunAgent) -> bool {
    let owner_id = plan_seed_of(&step.id).owner_id;
    owner_id.value() == agent.id
}

/// The step the agent works on, else its first.
fn step_of_agent<'a>(run: &'a RunSnapshot, agent: &RunAgent) -> Option<&'a PlanStep> {
    let mut owned = run.plan.iter().filter(|step| is_owned_by(step, agent));
    let first = owned.clone().next();
    let live = owned.find(|step| step.status == StepStatus::Running);
    live.or(first)
}

fn step_line_of(run: &RunSnapshot, step: Option<&PlanStep>) -> String {
    let Some(step) = step else {
        return "No step of the plan is its own".to_string();
    };
    let position = run
        .plan
        .iter()
        .position(|candidate| candidate.id == step.id);
    let number = position.unwrap_or(0) + 1;
    let count = run.plan.len();
    format!("Step {number} of {count}: {}", step.title)
}

fn step_text_of(run: &RunSnapshot, agent: &RunAgent) -> String {
    if agent.task.is_none() {
        return "Nothing assigned yet".to_string();
    }
    let step = step_of_agent(run, agent);
    step_line_of(run, step)
}

fn task_of(agent: &RunAgent) -> String {
    let task = agent.task.as_deref();
    task.unwrap_or(NO_TASK).to_string()
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

#[component]
fn AgentClock(status: AgentStatus, timespan: Timespan) -> Element {
    if status == AgentStatus::Running {
        return rsx! {
            LiveDuration {
                item: timespan,
                is_running: true,
                class: "text-muted-foreground text-xs",
            }
        };
    }
    if status == AgentStatus::Done {
        let text = done_text_of(timespan);
        return rsx! {
            span { class: "text-muted-foreground text-xs tabular-nums", "{text}" }
        };
    }
    rsx! {}
}

fn fill_kind_of(status: StepStatus, is_waiting: bool) -> Option<FillKind> {
    if status == StepStatus::Upcoming {
        return None;
    }
    if is_waiting {
        return Some(FillKind::Waiting);
    }
    if status == StepStatus::Skipped {
        return Some(FillKind::Skipped);
    }
    Some(FillKind::Fill)
}

fn fill_tone_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "bg-primary/70",
        StepStatus::Done => "bg-primary",
        _ => "",
    }
}

fn fill_class_of(kind: FillKind, status: StepStatus) -> String {
    match kind {
        FillKind::Waiting => cn(&["absolute inset-0", "bg-warning/10"]),
        FillKind::Skipped => cn(&["absolute inset-0", "bg-foreground/15"]),
        FillKind::Fill => cn(&["absolute inset-0", FILL, fill_tone_of(status)]),
    }
}

/// A running segment fills over the time its step usually takes, in one
/// transition on the compositor.
fn fill_style_of(kind: FillKind, expected_ms: f64) -> String {
    match kind {
        FillKind::Waiting => {
            let hatch = hatch_of("var(--warning)", HATCH_STRENGTH);
            format!("background-image:{hatch}")
        }
        FillKind::Skipped => String::new(),
        FillKind::Fill => format!("transition-duration:{expected_ms}ms"),
    }
}

#[component]
fn Segment(step: PlanStep, is_waiting: bool) -> Element {
    let seed = plan_seed_of(&step.id);
    let fill = fill_kind_of(step.status, is_waiting);
    let label = format!("{}, {}", seed.title, step.status.name());

    rsx! {
        li { class: SEGMENT,
            // Keyed by the kind in React: a new kind of fill comes in fresh,
            // and a fill that only changes tone keeps its transition.
            for kind in fill {
                span {
                    key: "{kind.key()}",
                    style: fill_style_of(kind, seed.expected_ms),
                    class: fill_class_of(kind, step.status),
                }
            }
            span { class: "sr-only", "{label}" }
        }
    }
}

fn is_step_waiting(run: &RunSnapshot, step: &PlanStep) -> bool {
    let owner_id = plan_seed_of(&step.id).owner_id;
    let is_owner_waiting = is_agent_waiting(run, owner_id.value());
    let is_running = step.status == StepStatus::Running;
    is_owner_waiting && is_running
}

#[component]
fn TimeStrip(run: RunSnapshot) -> Element {
    let is_empty = run.plan.is_empty();

    rsx! {
        div { class: "flex flex-col gap-1.5",
            ol { "aria-label": "Steps of the plan", class: "flex gap-1",
                for step in run.plan.iter() {
                    Segment {
                        key: "{step.id}",
                        step: step.clone(),
                        is_waiting: is_step_waiting(&run, step),
                    }
                }
                if is_empty {
                    li { class: "bg-foreground/10 h-1.5 flex-1 rounded-full",
                        span { class: "sr-only", "No plan yet" }
                    }
                }
            }
        }
    }
}

#[component]
fn MonitorBody(run: RunSnapshot, agent: RunAgent) -> Element {
    let task = task_of(&agent);
    let step_text = step_text_of(&run, &agent);
    let cost = agent.cost_usd.unwrap_or(0.0);
    let model = agent.model.clone().unwrap_or_default();
    let word = agent_status_word_of(agent.status);

    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex items-center gap-2.5",
                AgentTile { name: agent.name.clone(), series: agent.series }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    span { class: "truncate text-[13px] font-medium", "{agent.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{model}" }
                }
                span { class: "flex shrink-0 items-center gap-1.5 text-xs",
                    StatusDot { status: agent.status }
                    WordRoll { text: word, labels: agent_status_words() }
                }
            }
            div { class: "bg-foreground/[0.04] flex flex-col gap-1.5 rounded-lg p-3",
                // Keyed by the task in React: a new task fades in.
                for shown_task in [task] {
                    p {
                        key: "{shown_task}",
                        class: "min-h-5 text-[13px] leading-5 font-medium transition-opacity duration-300 starting:opacity-0",
                        "{shown_task}"
                    }
                }
                div { class: "text-muted-foreground flex items-center justify-between gap-3 text-xs",
                    span { class: "min-w-0 truncate", "{step_text}" }
                    span { class: "w-10 shrink-0 text-end",
                        AgentClock { status: agent.status, timespan: agent.timespan() }
                    }
                }
            }
            TimeStrip { run: run.clone() }
            div { class: "flex items-end justify-between gap-3",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    span { class: "text-muted-foreground text-xs", "Spent by {agent.name}" }
                    CostFigure { usd: cost, class: "text-2xl leading-8 font-semibold" }
                }
            }
        }
    }
}

/// The agent the page follows, what it does now, the steps of the plan in
/// time, and the request that waits on a person.
#[component]
pub fn Monitor(
    run: RunSnapshot,
    #[props(!optional)] focus_agent_id: Option<String>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
    class: &'static str,
) -> Element {
    let mut is_folded = use_signal(|| false);
    let body_id = use_id();
    let agent = monitored_agent_of(&run, focus_agent_id.as_deref()).cloned();
    let hue = wash_hue_of(run.status);
    let is_wash_shown = hue.is_some();
    let color = hue.unwrap_or("var(--info)");
    let is_open = !is_folded();
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);

    rsx! {
        Panel {
            panel: "monitor",
            title: "Monitor",
            class,
            wash: rsx! {
                Wash { color, is_shown: is_wash_shown }
            },
            meta: rsx! {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_expanded: "{is_open}",
                    aria_controls: "{body_id}",
                    aria_label: "Fold the monitor",
                    onclick: move |_| is_folded.toggle(),
                    class: "text-muted-foreground -me-1",
                    ChevronDownIcon { class: chevron_class }
                }
            },
            Fold { open: is_open, id: body_id.clone(),
                if let Some(agent) = agent {
                    MonitorBody { run: run.clone(), agent }
                }
            }
            ApprovalBlock { run: run.clone(), pressed, on_decide }
        }
    }
}
