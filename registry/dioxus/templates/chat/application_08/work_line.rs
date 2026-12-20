use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CircleXIcon;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{PLAN, plan_seed_of};
use super::session::{PlanRun, Stage, StepStatus};

const SEGMENT: &str = "h-1 min-w-0 flex-1 rounded-full transition-colors duration-300";

fn titles() -> Vec<String> {
    let titles = PLAN.iter().map(|seed| seed.title.to_string());
    titles.collect()
}

fn segment_tone_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "bg-foreground/10",
        StepStatus::Running => "bg-primary/45 animate-pulse",
        StepStatus::Waiting => "bg-warning",
        StepStatus::Done => "bg-primary",
        StepStatus::Skipped => "bg-foreground/10",
    }
}

fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "to do",
        StepStatus::Running => "running",
        StepStatus::Waiting => "waiting on you",
        StepStatus::Done => "done",
        StepStatus::Skipped => "skipped",
    }
}

fn current_run_of(plan: &[PlanRun]) -> Option<&PlanRun> {
    let live = plan.iter().find(|run| run.status == StepStatus::Running);
    if live.is_some() {
        return live;
    }
    plan.iter().find(|run| run.status == StepStatus::Waiting)
}

fn title_of(plan: &[PlanRun], stage: Stage, duration: &str) -> String {
    if stage == Stage::Done {
        return format!("Worked for {duration}");
    }
    if stage == Stage::Declined {
        return String::from("Run stopped at the request");
    }
    if stage == Stage::Stopped {
        return String::from("Stopped by you");
    }
    let current = current_run_of(plan);
    let Some(current) = current else {
        return String::from("Working");
    };
    plan_seed_of(current.id).title.to_string()
}

fn is_clock_running(stage: Stage) -> bool {
    let is_working = stage == Stage::Working;
    let is_answering = stage == Stage::Answering;
    is_working || is_answering
}

fn mark_of(stage: Stage) -> CallStatus {
    if stage == Stage::Asking {
        return CallStatus::Waiting;
    }
    if stage == Stage::Done {
        return CallStatus::Done;
    }
    CallStatus::Running
}

fn is_halted_in(stage: Stage) -> bool {
    let is_declined = stage == Stage::Declined;
    let is_stopped = stage == Stage::Stopped;
    is_declined || is_stopped
}

/// The run in one line under the thought: the step it is on, how long it
/// has worked, and a bar with one segment per step.
#[component]
pub fn WorkLine(
    plan: Vec<PlanRun>,
    stage: Stage,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    /// False while the details are already on screen.
    can_show_details: bool,
    on_show_details: EventHandler<()>,
) -> Element {
    let span = Timespan {
        started_at,
        ended_at,
    };
    let end = ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(span, end);
    let duration = format_duration(elapsed);
    let title = title_of(&plan, stage, &duration);
    let is_halted = is_halted_in(stage);
    let is_waiting = stage == Stage::Asking;
    rsx! {
        div { class: "flex flex-col gap-2 px-1",
            div { class: "flex h-7 items-center gap-2 text-[13px]",
                if !is_halted {
                    CallStatusMark { status: mark_of(stage) }
                }
                if is_halted {
                    CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
                }
                span { class: "min-w-0 truncate font-medium",
                    WordRoll { text: title, labels: titles() }
                }
                if is_clock_running(stage) {
                    LiveDuration {
                        item: span,
                        is_running: true,
                        class: "text-muted-foreground w-10 shrink-0 text-xs",
                    }
                }
                if is_waiting {
                    span { class: "text-warning-foreground shrink-0 text-xs", "Waiting on you" }
                }
                if can_show_details {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_show_details.call(()),
                        class: "text-muted-foreground ms-auto h-6 shrink-0 px-2",
                        "Run details"
                    }
                }
            }
            ol { aria_label: "Steps of the run", class: "flex gap-1",
                for run in plan {
                    li {
                        key: "{run.id.key()}",
                        class: cn(&[SEGMENT, segment_tone_of(run.status)]),
                        span { class: "sr-only",
                            "{plan_seed_of(run.id).title}, {step_word_of(run.status)}"
                        }
                    }
                }
            }
        }
    }
}
