use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, MinusIcon, WandIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{StepKind, StepSeed, step_seed_of};
use super::session::{StepRun, StepStatus};

const ROW: &str = "relative flex gap-2.5 pb-3 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) last:pb-0 starting:translate-y-1 starting:opacity-0";

const KIND_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -mx-1.5 flex cursor-pointer flex-col rounded-md px-1.5 text-start outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const DETAILS: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] mt-1.5 flex flex-col gap-1 rounded-lg p-2.5 font-mono text-xs leading-relaxed";

const CLOCK: &str = "text-muted-foreground w-10 shrink-0 text-end text-xs";

fn kind_word_of(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Tool => "Tool",
        StepKind::Skill => "Skill",
    }
}

fn step_tile_of(seed: &'static StepSeed) -> Element {
    if let Some(brand) = seed.brand {
        let title = seed.product.unwrap_or_default();
        return rsx! {
            BrandTile { brand, size: BrandTileSize::Lg, title }
        };
    }
    rsx! {
        span { "aria-hidden": "true", class: KIND_TILE,
            WandIcon { class: "size-3.5" }
        }
    }
}

/// The status mark's look for a step that runs, waits or is done. A
/// skipped step shows a dash in its place.
fn call_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Running => CallStatus::Running,
        StepStatus::Waiting => CallStatus::Waiting,
        StepStatus::Done | StepStatus::Skipped => CallStatus::Done,
    }
}

fn status_key_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "running",
        StepStatus::Waiting => "waiting",
        StepStatus::Done => "done",
        StepStatus::Skipped => "skipped",
    }
}

fn timespan_of(run: StepRun) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn done_duration_of(run: StepRun) -> String {
    let span = timespan_of(run);
    let end = run.ended_at.unwrap_or_default();
    let elapsed = elapsed_of(span, end);
    format_duration(elapsed)
}

fn subline_of(seed: &StepSeed, status: StepStatus) -> &'static str {
    match status {
        StepStatus::Done => seed.done_summary,
        StepStatus::Skipped => "Nothing was sent",
        StepStatus::Running | StepStatus::Waiting => seed.detail,
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// One call of the agent: what it does, its status and duration, and what
/// went in and came out once opened. What it produced shows under it.
#[component]
pub fn CallRow(run: StepRun, is_last: bool, children: Element) -> Element {
    let mut is_open = use_signal(|| false);
    let details_id = use_id();
    let seed = step_seed_of(run.id);
    let status = run.status;
    let is_skipped = status == StepStatus::Skipped;
    let is_running = status == StepStatus::Running;
    let is_done = status == StepStatus::Done;
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open())]);
    let done_clock_class = cn(&[CLOCK, "tabular-nums"]);
    let status_key = status_key_of(status);
    let fold_id = details_id.clone();

    rsx! {
        li { class: ROW,
            if !is_last {
                span {
                    "aria-hidden": "true",
                    class: "bg-border absolute start-3.5 top-8 bottom-1 w-px",
                }
            }
            {step_tile_of(seed)}
            div { class: "flex min-w-0 flex-1 flex-col",
                button {
                    r#type: "button",
                    aria_expanded: "{is_open}",
                    aria_controls: details_id,
                    onclick: move |_| is_open.toggle(),
                    class: TOGGLE,
                    span { class: "flex h-7 items-center gap-2 text-[13px]",
                        span { class: "min-w-0 truncate font-medium", "{seed.title}" }
                        if is_skipped {
                            span { class: "inline-flex size-4 shrink-0 items-center justify-center",
                                MinusIcon { class: "text-muted-foreground size-4" }
                                span { class: "sr-only", "Not run" }
                            }
                        } else {
                            CallStatusMark { status: call_status_of(status) }
                        }
                        if is_running {
                            LiveDuration {
                                item: timespan_of(run),
                                is_running: true,
                                class: CLOCK,
                            }
                        }
                        if is_done {
                            span { class: done_clock_class, "{done_duration_of(run)}" }
                        }
                        ChevronDownIcon { class: chevron_class }
                    }
                    span { class: "text-muted-foreground min-h-5 text-xs leading-5",
                        span { class: "text-foreground/70", "{kind_word_of(seed.kind)}" }
                        span { "aria-hidden": "true", " · " }
                        // Keyed by status in React: the line comes back and fades in.
                        for shown_key in [status_key] {
                            span {
                                key: "{shown_key}",
                                class: "transition-opacity duration-300 starting:opacity-0",
                                "{subline_of(seed, status)}"
                            }
                        }
                    }
                }
                Fold { open: is_open(), id: fold_id,
                    dl { class: DETAILS,
                        div { class: "flex gap-1.5",
                            dt { class: "text-muted-foreground shrink-0", "Input" }
                            dd { class: "min-w-0 break-words", "{seed.input}" }
                        }
                        div { class: "flex gap-1.5",
                            dt { class: "text-muted-foreground shrink-0", "Result" }
                            dd { class: "min-w-0 break-words", "{seed.output}" }
                        }
                    }
                }
                {children}
            }
        }
    }
}
