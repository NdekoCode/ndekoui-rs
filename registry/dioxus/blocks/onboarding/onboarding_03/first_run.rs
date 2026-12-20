use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::{
    CallStatus, PlanStep, StepStatus, ToolCall, series_color_of,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::wash::Wash;

use super::data::{AGENT_SEED, AGENT_SERIES, ModelId, model_of};
use super::run::{Run, RunTask, calls_of, is_run_done, plan_of, result_of, run_times_of, tasks_of};

const DURATION: &str = "text-muted-foreground w-12 shrink-0 text-end text-xs";

const LAND: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

/// motion's default `easeOut`, which the quick exit takes.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// The result settles from a slightly larger size.
const LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: HIDDEN,
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

/// Reduced motion keeps the fade.
const FADING_IN: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn landing_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADING_IN;
    }
    LANDING
}

fn run_word_of(is_done: bool) -> &'static str {
    if is_done {
        return "Done";
    }
    "Running"
}

const fn step_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Upcoming => "Upcoming",
        StepStatus::Running => "Running",
        StepStatus::Done => "Done",
        StepStatus::Failed => "Failed",
        StepStatus::Skipped => "Skipped",
    }
}

fn step_ink_of(status: StepStatus) -> &'static str {
    if status == StepStatus::Upcoming {
        return "text-muted-foreground";
    }
    "text-foreground"
}

fn glyph_view_of(status: StepStatus, starts_at_rest: bool) -> Element {
    if status == StepStatus::Done {
        return rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
                pace: DrawnCheckPace::Calm,
                starts_at_rest,
            }
        };
    }
    if status == StepStatus::Running {
        return rsx! {
            LoaderIcon { class: "text-primary-ink size-4 animate-spin" }
        };
    }
    rsx! {
        span { class: "hairline-ring ring-foreground/25 size-3.5 rounded-full" }
    }
}

/// A step of the plan. Its mark swaps as it runs; a step done when the row
/// first draws shows its check at once.
#[component]
fn PlanRow(step: PlanStep) -> Element {
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    let status = step.status;
    let swap_key = status.name();
    let glyph = glyph_view_of(status, starts_at_rest);
    let ink = step_ink_of(status);
    let title_class = cn(&[
        "min-w-0 flex-1 truncate transition-colors duration-200",
        ink,
    ]);
    let word = step_word_of(status);
    rsx! {
        li { class: "flex h-7 items-center gap-2.5 text-[13px]",
            span { class: "flex size-[18px] shrink-0 items-center justify-center",
                Swap { swap_key, {glyph} }
            }
            span { class: title_class,
                span { class: "sr-only", "{word}: " }
                "{step.title}"
            }
        }
    }
}

/// What the call found unfolds under it once it is done. The time sits in
/// a box of its own width.
#[component]
fn CallRow(call: ToolCall, task: RunTask) -> Element {
    let is_running = call.status == CallStatus::Running;
    let is_done = call.status == CallStatus::Done;
    let has_started = call.started_at.is_some();
    let item = call.timespan();
    rsx! {
        li { class: "flex items-start gap-2.5",
            BrandTile { brand: task.tool.brand, size: BrandTileSize::Lg }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "py-1 text-[13px] leading-5 text-pretty", "{call.label}" }
                Fold { open: is_done,
                    p { class: "text-muted-foreground pb-0.5 text-xs text-pretty",
                        "{task.task.finding}"
                    }
                }
            }
            span { class: "flex h-7 shrink-0 items-center gap-2",
                span { class: DURATION,
                    if has_started {
                        LiveDuration { item, is_running }
                    }
                }
                CallStatusMark { status: call.status }
            }
        }
    }
}

/// What the run hands back, landing under the tray once the run is over.
#[component]
fn ResultCard(run: Run, is_done: bool, on_run_again: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = landing_of(should_reduce_motion());
    let card = use_presence(is_done, motion);
    let result = result_of(&run);
    rsx! {
        if card.is_mounted() {
            section {
                "aria-label": "Result of the first run",
                class: "bg-success/10 flex flex-col gap-2 rounded-lg p-3.5",
                style: card.style(),
                "data-ndekoui-presence": card.mark(),
                onmounted: move |event| card.on_mounted(event),
                div { class: "flex items-center gap-2",
                    CircleCheckIcon { class: "text-success-foreground size-4 shrink-0" }
                    h3 { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        "First job done"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        "data-run-again": "true",
                        onclick: move |_| on_run_again.call(()),
                        class: "-my-1 -me-1.5",
                        RotateCcwIcon {}
                        "Run again"
                    }
                }
                p { class: "text-[13px] leading-relaxed text-pretty", "{result}" }
            }
        }
    }
}

/// The first job of the agent as it happens: the plan ticks, two tools are
/// called and the result lands under them. The tray wears the ink of a run
/// in progress while it lasts.
#[component]
pub fn FirstRun(
    run: Run,
    agent_name: String,
    model: ModelId,
    on_run_again: EventHandler<()>,
) -> Element {
    let is_done = is_run_done(&run);
    let is_running = !is_done;
    let plan = plan_of(&run);
    let calls = calls_of(&run);
    let tasks = tasks_of(&run.tools);
    let picked = model_of(model);
    let run_word = run_word_of(is_done);
    let name = agent_name.trim();
    let times = run_times_of(&run);
    let mut call_rows = Vec::new();
    for (index, call) in calls.into_iter().enumerate() {
        let task = tasks.get(index);
        let Some(&task) = task else {
            continue;
        };
        call_rows.push(rsx! {
            CallRow { key: "{index}", call, task }
        });
    }
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "bg-foreground/[0.04] relative isolate flex flex-col gap-3 rounded-lg p-3",
                Wash { color: "var(--info)", is_shown: is_running }
                div { class: "flex items-center gap-2.5",
                    MeshTile {
                        seed: AGENT_SEED,
                        color: series_color_of(AGENT_SERIES),
                        size: MeshTileSize::Lg,
                    }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        p { class: "truncate text-[13px] font-medium", "{name}" }
                        p { class: "text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs",
                            BrandTile { brand: picked.brand, size: BrandTileSize::Sm }
                            span { class: "truncate", "{picked.name}" }
                        }
                    }
                    div { class: "flex shrink-0 flex-col items-end text-xs",
                        Swap { swap_key: run_word, class: "font-medium", "{run_word}" }
                        LiveDuration {
                            item: times,
                            is_running,
                            class: "text-muted-foreground w-12 text-end",
                        }
                    }
                }
                ol { "aria-label": "Plan", class: "flex flex-col",
                    for (index, step) in plan.into_iter().enumerate() {
                        PlanRow { key: "{index}", step }
                    }
                }
                ul { "aria-label": "Tool calls", class: "flex flex-col gap-2",
                    {call_rows.into_iter()}
                }
            }
            ResultCard { run: run.clone(), is_done, on_run_again }
        }
    }
}
