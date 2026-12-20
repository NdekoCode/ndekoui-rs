use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ListChecksIcon, LoaderIcon, MinusIcon};
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    CallStatus, Timespan, elapsed_of, format_duration, format_tokens,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::progress::Progress;

use super::data::{CONTEXT_LIMIT, ModelId, Tokens, call_seed_of, model_of, plan_seed_of};
use super::session::{CallRun, CallRunStatus, PlanRun, Stage, StepStatus};

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const SECTION_TITLE: &str = "text-muted-foreground text-xs font-medium";

const MARK_BOX: &str = "flex size-4 shrink-0 items-center justify-center";

const PLAN_TITLE: &str = "min-w-0 flex-1 truncate";

fn status_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "No run yet",
        Stage::Thinking => "Thinking",
        Stage::Working => "Working",
        Stage::Asking => "Waiting on you",
        Stage::Answering => "Writing the answer",
        Stage::Done => "Done",
        Stage::Declined => "Stopped at the request",
        Stage::Stopped => "Stopped",
    }
}

fn step_mark_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Waiting => CallStatus::Waiting,
        StepStatus::Done => CallStatus::Done,
        _ => CallStatus::Running,
    }
}

fn call_mark_status_of(status: CallRunStatus) -> CallStatus {
    match status {
        CallRunStatus::Waiting => CallStatus::Waiting,
        CallRunStatus::Done => CallStatus::Done,
        _ => CallStatus::Running,
    }
}

fn title_tone_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Skipped {
        return "text-muted-foreground line-through";
    }
    if status == StepStatus::Upcoming {
        return "text-muted-foreground";
    }
    ""
}

fn timespan_of(run: PlanRun) -> Timespan {
    Timespan {
        started_at: run.started_at,
        ended_at: run.ended_at,
    }
}

fn done_count_of(plan: &[PlanRun]) -> usize {
    let done = plan.iter().filter(|run| run.status == StepStatus::Done);
    done.count()
}

/// The mark of a step or a call the run skipped.
#[component]
fn SkippedMark() -> Element {
    rsx! {
        span { class: MARK_BOX,
            MinusIcon { class: "text-muted-foreground size-4" }
            span { class: "sr-only", "Skipped" }
        }
    }
}

/// Where a step stands: a dot to do, a dash skipped, else its call mark.
#[component]
fn StepMark(status: StepStatus) -> Element {
    if status == StepStatus::Upcoming {
        return rsx! {
            span { class: MARK_BOX,
                span { class: "bg-muted-foreground/40 size-1.5 rounded-full" }
                span { class: "sr-only", "To do" }
            }
        };
    }
    if status == StepStatus::Skipped {
        return rsx! {
            SkippedMark {}
        };
    }
    rsx! {
        CallStatusMark { status: step_mark_status_of(status) }
    }
}

/// How long a step has run, or ran.
#[component]
fn PlanClock(run: PlanRun) -> Element {
    if run.status == StepStatus::Running {
        return rsx! {
            LiveDuration {
                item: timespan_of(run),
                is_running: true,
                class: "text-muted-foreground w-10 shrink-0 text-end text-xs",
            }
        };
    }
    if run.status == StepStatus::Done {
        let ended_at = run.ended_at.unwrap_or(0.0);
        let elapsed = elapsed_of(timespan_of(run), ended_at);
        let duration = format_duration(elapsed);
        return rsx! {
            span { class: "text-muted-foreground w-10 shrink-0 text-end text-xs tabular-nums",
                "{duration}"
            }
        };
    }
    rsx! {}
}

/// The steps the run planned, and how far it went.
#[component]
fn PlanSection(plan: Vec<PlanRun>, stage: Stage) -> Element {
    let count = plan.len();
    let is_empty = count == 0;
    let is_thinking = stage == Stage::Thinking;
    let is_planning = is_empty && is_thinking;
    let done_count = done_count_of(&plan);
    rsx! {
        section { class: "flex flex-col gap-1.5",
            h3 { class: cn(&[SECTION_TITLE, "flex items-center gap-1.5"]),
                "Plan"
                if !is_empty {
                    span { class: "tabular-nums", "{done_count} of {count}" }
                }
            }
            if is_planning {
                p { class: "text-muted-foreground flex h-8 items-center gap-2 text-[13px]",
                    LoaderIcon { class: "size-4 animate-spin" }
                    "Making a plan"
                }
            }
            ol { aria_label: "Plan", class: "flex flex-col",
                for run in plan {
                    li {
                        key: "{run.id.key()}",
                        class: "flex h-8 items-center gap-2 text-[13px] transition-opacity duration-300 starting:opacity-0",
                        StepMark { status: run.status }
                        span { class: cn(&[PLAN_TITLE, title_tone_of(run.status)]),
                            "{plan_seed_of(run.id).title}"
                        }
                        PlanClock { run }
                    }
                }
            }
        }
    }
}

/// One tool call, with its tokens and where it stands.
#[component]
fn CallRow(call: CallRun) -> Element {
    let seed = call_seed_of(call.id);
    let total = seed.input_tokens + seed.output_tokens;
    let tokens = format_tokens(f64::from(total));
    let is_skipped = call.status == CallRunStatus::Skipped;
    rsx! {
        li { class: "flex items-center gap-2.5 py-1 transition-opacity duration-300 starting:opacity-0",
            BrandTile {
                brand: seed.brand,
                size: BrandTileSize::Lg,
                title: seed.product,
            }
            span { class: "flex min-w-0 flex-1 flex-col leading-tight",
                span { class: "truncate text-[13px]", "{seed.title}" }
                span { class: "text-muted-foreground truncate text-xs tabular-nums",
                    "{seed.product}, {tokens} tokens"
                }
            }
            if is_skipped {
                SkippedMark {}
            } else {
                CallStatusMark { status: call_mark_status_of(call.status) }
            }
        }
    }
}

/// The tools the run called.
#[component]
fn CallsSection(calls: Vec<CallRun>) -> Element {
    let count = calls.len();
    let is_empty = count == 0;
    rsx! {
        section { class: "flex flex-col gap-1.5",
            h3 { class: cn(&[SECTION_TITLE, "flex items-center gap-1.5"]),
                "Calls"
                if !is_empty {
                    span { class: "tabular-nums", "{count}" }
                }
            }
            if is_empty {
                p { class: "text-muted-foreground text-xs leading-5",
                    "The tools the assistant uses are listed here, with what each one cost in tokens."
                }
            }
            ul { aria_label: "Tool calls", class: "flex flex-col",
                for call in calls {
                    CallRow { key: "{call.id.key()}", call }
                }
            }
        }
    }
}

/// What the run cost, the tokens it used and the share of the context
/// window they fill.
#[component]
fn UsageSection(tokens: Tokens, cost_usd: f64, model: ModelId) -> Element {
    let total = tokens.input + tokens.output;
    let used = f64::from(total) * 100.0;
    let context_share = used / f64::from(CONTEXT_LIMIT);
    let option = model_of(model);
    let tokens_in = format_tokens(f64::from(tokens.input));
    let tokens_out = format_tokens(f64::from(tokens.output));
    let total_line = format_tokens(f64::from(total));
    let limit_line = format_tokens(f64::from(CONTEXT_LIMIT));
    rsx! {
        section { class: "flex flex-col gap-2.5",
            h3 { class: SECTION_TITLE, "Usage" }
            div { class: "bg-foreground/[0.04] flex flex-col gap-3 rounded-lg p-3",
                div { class: "flex items-end justify-between gap-3",
                    div { class: "flex min-w-0 flex-col gap-0.5",
                        span { class: "text-muted-foreground text-xs", "Cost" }
                        MotionNumber {
                            value: cost_usd,
                            format: COST_FORMAT,
                            class: "text-2xl leading-8 font-semibold",
                        }
                    }
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
                dl { class: "grid grid-cols-2 gap-3 text-xs",
                    div { class: "flex flex-col gap-0.5",
                        dt { class: "text-muted-foreground", "Tokens in" }
                        dd { class: "text-[13px] font-medium tabular-nums", "{tokens_in}" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        dt { class: "text-muted-foreground", "Tokens out" }
                        dd { class: "text-[13px] font-medium tabular-nums", "{tokens_out}" }
                    }
                }
                Progress { value: context_share, aria_label: "Context window used" }
                p { class: "text-muted-foreground flex items-center justify-between gap-2 text-xs tabular-nums",
                    span { "{total_line} of {limit_line} context" }
                    span { class: "flex items-center gap-1.5",
                        BrandTile { brand: option.brand, size: BrandTileSize::Sm }
                        "{option.name}"
                    }
                }
            }
        }
    }
}

/// The run behind the answer: its plan, the tools it called and what the
/// run cost.
#[component]
pub fn RunDetails(
    stage: Stage,
    plan: Vec<PlanRun>,
    calls: Vec<CallRun>,
    tokens: Tokens,
    cost_usd: f64,
    run_model: ModelId,
    has_run: bool,
    empty_line: &'static str,
    class: &'static str,
) -> Element {
    let status = status_word_of(stage);
    rsx! {
        div { class: cn(&["flex min-h-0 flex-col gap-4", class]),
            header { class: "flex items-center gap-2.5",
                span {
                    aria_hidden: "true",
                    class: "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md",
                    ListChecksIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h2 { class: "truncate text-sm font-medium", "Run details" }
                    if has_run {
                        Swap {
                            swap_key: status,
                            class: "text-muted-foreground text-xs",
                            "{status}"
                        }
                    }
                }
            }
            div { class: "-mx-1.5 flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-1.5",
                if has_run {
                    PlanSection { plan, stage }
                    CallsSection { calls }
                    UsageSection { tokens, cost_usd, model: run_model }
                } else {
                    p { class: "text-muted-foreground text-[13px] leading-relaxed",
                        "{empty_line}"
                    }
                }
            }
        }
    }
}
