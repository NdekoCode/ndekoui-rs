use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BlocksIcon, LoaderIcon, MinusIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    CallStatus, PlanStep, RunSnapshot, RunStatus, StepStatus, ToolCall,
};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::live_duration::LiveDuration;

use super::data::call_brand_of;

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const STEP_TITLE: &str = "min-w-0 flex-1 truncate transition-colors duration-200";

const CALL_FALLBACK_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

fn run_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not started",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn is_live(status: RunStatus) -> bool {
    let is_running = status == RunStatus::Running;
    let is_waiting = status == RunStatus::Waiting;
    is_running || is_waiting
}

fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn step_text_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Upcoming {
        return "text-muted-foreground";
    }
    if status == StepStatus::Skipped {
        return "text-muted-foreground line-through";
    }
    "text-foreground"
}

fn key_of_call(call: &ToolCall) -> String {
    call.id.clone()
}

/// How many steps of the plan are done.
pub fn done_steps_of(run: &RunSnapshot) -> usize {
    let done = run
        .plan
        .iter()
        .filter(|step| step.status == StepStatus::Done);
    done.count()
}

/// What a step shows beside its title: a drawn check once done, a spinner
/// while it runs, a dash once skipped, a ring before.
#[component]
fn StepGlyph(status: StepStatus) -> Element {
    if status == StepStatus::Done {
        return rsx! {
            DrawnCheck { entrance: DrawnCheckEntrance::Draw }
        };
    }
    if status == StepStatus::Running {
        return rsx! {
            LoaderIcon { class: "text-primary-ink size-4 animate-spin" }
        };
    }
    if status == StepStatus::Skipped {
        return rsx! {
            MinusIcon { class: "text-muted-foreground size-4" }
        };
    }
    rsx! {
        span { class: "hairline-ring ring-foreground/25 size-[14px] rounded-full" }
    }
}

/// The mark of the product behind a tool, or a plain tile.
#[component]
fn CallTile(brand: Option<BrandSlug>) -> Element {
    let Some(brand) = brand else {
        return rsx! {
            span { class: CALL_FALLBACK_TILE,
                BlocksIcon { class: "size-3.5" }
            }
        };
    };
    rsx! {
        BrandTile { brand, size: BrandTileSize::Lg }
    }
}

/// One step of the plan; its glyph swaps as its status moves on.
#[component]
fn PlanRow(step: PlanStep) -> Element {
    let status = step.status;
    let step_word = step_word_of(status);
    let title_class = cn(&[STEP_TITLE, step_text_of(status)]);

    rsx! {
        li { class: "flex h-8 items-center gap-2.5 text-[13px]",
            span { class: "flex size-[18px] shrink-0 items-center justify-center",
                Swap { swap_key: status.name(),
                    StepGlyph { status }
                }
                span { class: "sr-only", "{step_word}" }
            }
            span { class: title_class, "{step.title}" }
        }
    }
}

/// A tool call, entering, at rest or leaving.
#[component]
fn CallItem(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let brand = call_brand_of(&call.tool);
    let is_running = call.status == CallStatus::Running;

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-10 items-center gap-2.5 text-[13px]",
                CallTile { brand }
                span { class: "min-w-0 flex-1 truncate", "{call.label}" }
                LiveDuration {
                    item: call.timespan(),
                    is_running,
                    class: "text-muted-foreground w-10 shrink-0 text-end text-xs",
                }
                CallStatusMark { status: call.status }
            }
        }
    }
}

/// The calls of the run. Mounted with the first call, which then shows at
/// rest; the later ones open in.
#[component]
fn CallList(calls: Vec<ToolCall>, motion: PresenceMotion) -> Element {
    let list = use_presence_list(&calls, key_of_call, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        section { aria_label: "Tool calls", class: "flex flex-col gap-1",
            h3 { class: "text-muted-foreground text-xs", "Tool calls" }
            ul { class: "flex flex-col",
                for row in rows {
                    CallItem {
                        key: "{row.key}",
                        call: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

/// The run beside the conversation: the cost so far, the run's status and
/// time, the plan ticking and each tool call as it runs.
#[component]
pub fn RunPanel(run: RunSnapshot, #[props(default)] class: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let has_started = run.status != RunStatus::Idle;
    let has_calls = !run.calls.is_empty();
    let run_word = run_word_of(run.status);
    let is_running = is_live(run.status);
    let classes = cn(&["flex flex-col gap-5", class]);

    rsx! {
        div { class: classes,
            div { class: "flex items-end justify-between gap-3",
                div { class: "flex flex-col gap-1",
                    span { class: "text-muted-foreground text-xs", "Cost so far" }
                    MotionNumber {
                        value: run.usage.cost_usd,
                        format: COST_FORMAT,
                        class: "text-2xl leading-none font-semibold",
                    }
                }
                div { class: "flex flex-col items-end gap-1 text-xs",
                    Swap { swap_key: run_word, class: "font-medium", "{run_word}" }
                    LiveDuration {
                        item: run.timespan(),
                        is_running,
                        class: "text-muted-foreground w-12 text-end",
                    }
                }
            }

            if !has_started {
                p { class: "text-muted-foreground bg-foreground/[0.04] rounded-lg p-3 text-[13px]",
                    "The plan, each tool call and the cost show up here once you send."
                }
            }

            if has_started {
                section { aria_label: "Plan", class: "flex flex-col gap-1",
                    h3 { class: "text-muted-foreground text-xs", "Plan" }
                    ol { class: "flex flex-col",
                        for step in run.plan.clone() {
                            PlanRow { key: "{step.id}", step }
                        }
                    }
                }
            }

            if has_calls {
                CallList { calls: run.calls.clone(), motion: row_motion }
            }

            p { class: "text-muted-foreground mt-auto text-xs", "Illustrative costs and durations" }
        }
    }
}
