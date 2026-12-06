use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{HourglassIcon, LoaderIcon, MinusIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{PLAN_STEPS, TILES};
use super::session::PlanStatus;
use super::tile::Tile;

fn status_word_entry_of(plan_status: PlanStatus) -> &'static str {
    match plan_status {
        PlanStatus::Upcoming => "Upcoming",
        PlanStatus::Running => "Running",
        PlanStatus::Waiting => "Waiting for you",
        PlanStatus::Done => "Done",
        PlanStatus::Skipped => "Skipped",
    }
}

fn lifted_of(status: PlanStatus) -> Option<&'static str> {
    let is_active = status == PlanStatus::Running || status == PlanStatus::Waiting;
    if is_active {
        return Some("bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.06]");
    }
    None
}

fn muted_of(status: PlanStatus) -> Option<&'static str> {
    let is_quiet = status == PlanStatus::Upcoming || status == PlanStatus::Skipped;
    if is_quiet {
        return Some("text-muted-foreground");
    }
    None
}

fn plan_status_text(plan_status: PlanStatus) -> &'static str {
    match plan_status {
        PlanStatus::Upcoming => "upcoming",
        PlanStatus::Running => "running",
        PlanStatus::Waiting => "waiting",
        PlanStatus::Done => "done",
        PlanStatus::Skipped => "skipped",
    }
}

#[component]
fn StepGlyph(status: PlanStatus) -> Element {
    if status == PlanStatus::Done {
        return rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
            }
        };
    }
    if status == PlanStatus::Running {
        return rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        };
    }
    if status == PlanStatus::Waiting {
        return rsx! {
            HourglassIcon { class: "text-warning-foreground size-4" }
        };
    }
    if status == PlanStatus::Skipped {
        return rsx! {
            MinusIcon { class: "text-muted-foreground size-4" }
        };
    }
    rsx! {
        span { class: "hairline-ring ring-foreground/25 size-3.5 rounded-full" }
    }
}

#[component]
pub fn PlanTile(steps: Vec<PlanStatus>, done_count: i32) -> Element {
    let copy = &TILES.plan;
    let done_count_value = f64::from(done_count);
    let text = PLAN_STEPS.len();
    rsx! {
        Tile { copy,
            div { class: "flex flex-col gap-2",
                p { class: "text-muted-foreground flex items-baseline gap-1 px-2 text-xs tabular-nums",
                    MotionNumber { value: done_count_value }
                    span {
                        "of "
                        "{text}"
                        " done"
                    }
                }
                ol { aria_label: "Plan", class: "flex flex-col gap-0.5",
                    {
                        (0..)
                            .zip(PLAN_STEPS.iter().copied())
                            .map(|(index, title)| {
                                let status = steps[usize::try_from(index).unwrap_or_default()];
                                rsx! {
                                    li {
                                        key: "{title}",
                                        class: cn(
                                            &[
                                                "flex h-8 items-center gap-2.5 rounded-lg px-2 text-[13px] transition-[background-color,box-shadow] duration-200",
                                                lifted_of(status).unwrap_or_default(),
                                            ],
                                        ),
                                        span { class: "flex size-[18px] shrink-0 items-center justify-center",
                                            Swap { swap_key: plan_status_text(status),
                                                StepGlyph { status }
                                            }
                                        }
                                        span {
                                            class: cn(
                                                &[
                                                    "min-w-0 flex-1 truncate transition-colors duration-200",
                                                    muted_of(status).unwrap_or_default(),
                                                ],
                                            ),
                                            span { class: "sr-only",
                                                {status_word_entry_of(status)}
                                                ": "
                                            }
                                            "{title}"
                                        }
                                    }
                                }
                            })
                    }
                }
            }
        }
    }
}
