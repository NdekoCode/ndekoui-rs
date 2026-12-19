use dioxus::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{CHECK_COUNT, CHECKS};
use super::session::{Check, Checks, check_at, passed_count_of};

fn fill_of(passed: usize) -> String {
    let share = passed as f64 / CHECK_COUNT as f64;
    format!("transform:scaleX({share})")
}

#[component]
fn CheckRow(name: &'static str, check: Check) -> Element {
    let is_running = check.status == CallStatus::Running;
    let is_rerun = check.attempt > 1;
    let attempt = check.attempt;

    rsx! {
        li { class: "flex h-9 items-center gap-2.5 text-[13px]",
            CallStatusMark { status: check.status }
            span { class: "min-w-0 flex-1 truncate", "{name}" }
            if is_rerun {
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "transition-opacity duration-300 starting:opacity-0",
                    "Run {attempt}"
                }
            }
            LiveDuration {
                item: check.span,
                is_running,
                class: "text-muted-foreground w-10 shrink-0 text-end text-xs",
            }
        }
    }
}

/// The pull request's checks: how many passed, a bar that fills with them,
/// and a row per check with its status, its run and how long it took.
#[component]
pub fn ChecksBox(checks: Option<Checks>) -> Element {
    let passed = passed_count_of(&checks);
    let passed_value = passed as f64;
    let fill_style = fill_of(passed);
    let has_checks = checks.is_some();

    rsx! {
        section { "aria-label": "Checks", class: "flex flex-col gap-3",
            div { class: "flex items-end justify-between gap-3",
                h3 { class: "text-sm font-medium", "Checks" }
                p { class: "text-muted-foreground text-xs",
                    MotionNumber {
                        value: passed_value,
                        class: "text-foreground text-xl leading-none font-semibold",
                    }
                    " of {CHECK_COUNT} passed"
                }
            }
            div {
                role: "progressbar",
                "aria-label": "Checks passed",
                "aria-valuemin": "0",
                "aria-valuemax": "{CHECK_COUNT}",
                "aria-valuenow": "{passed}",
                class: "bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full",
                div {
                    style: fill_style,
                    class: "bg-success h-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong)",
                }
            }
            if has_checks {
                ul { class: "flex flex-col",
                    for info in CHECKS.iter() {
                        CheckRow {
                            key: "{info.name}",
                            name: info.name,
                            check: check_at(&checks, info.id),
                        }
                    }
                }
            } else {
                p { class: "text-muted-foreground text-[13px]",
                    "Checks start when the pull request opens"
                }
            }
        }
    }
}
