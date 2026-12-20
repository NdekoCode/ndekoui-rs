use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::streamed_text::{shown_count_of, use_revealed_count};

use super::data::{FAILING_RUN, LogLine, LogTone, PASSING_RUN, TEST_COUNT};
use super::session::{LOG_MS, TestRun};

const PASSING_BEFORE_THE_FIX: usize = TEST_COUNT - 1;

const CELL: &str = "h-1.5 flex-1 rounded-full transition-colors duration-500";

const FIGURE: &str = "text-2xl leading-8 font-semibold transition-colors duration-500";

const LOG_LINE: &str = "block min-h-[1lh] break-words whitespace-pre-wrap";

const LINE_IN: &str = "transition-opacity duration-150 starting:opacity-0";

const LOG_RUN: &str = "flex flex-col transition-opacity duration-500";

const LOG: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] focus-visible:ring-ring/25 min-h-0 flex-1 overflow-y-auto rounded-lg font-mono text-xs leading-5 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

fn log_tone_of(tone: LogTone) -> &'static str {
    match tone {
        LogTone::Plain => "text-foreground/85",
        LogTone::Muted => "text-muted-foreground",
        LogTone::Fail => "text-destructive-ink",
        LogTone::Pass => "text-success-foreground",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellTone {
    Idle,
    Pass,
    Fail,
}

fn cell_class_of(tone: CellTone) -> &'static str {
    match tone {
        CellTone::Idle => "bg-foreground/15",
        CellTone::Pass => "bg-success",
        CellTone::Fail => "bg-destructive",
    }
}

fn run_key_of(test_run: TestRun) -> &'static str {
    match test_run {
        TestRun::NoRun => "none",
        TestRun::Failing => "failing",
        TestRun::Failed => "failed",
        TestRun::Passing => "passing",
        TestRun::Passed => "passed",
    }
}

fn has_failed_in(test_run: TestRun) -> bool {
    let is_failed = test_run == TestRun::Failed;
    let is_passing = test_run == TestRun::Passing;
    is_failed || is_passing
}

/// While the second run streams, the result of the first one still stands.
fn passed_of(test_run: TestRun) -> Option<usize> {
    if test_run == TestRun::Passed {
        return Some(TEST_COUNT);
    }
    if has_failed_in(test_run) {
        return Some(PASSING_BEFORE_THE_FIX);
    }
    None
}

fn cell_tone_of(index: usize, passed: Option<usize>) -> CellTone {
    let Some(passed) = passed else {
        return CellTone::Idle;
    };
    if index < passed {
        return CellTone::Pass;
    }
    CellTone::Fail
}

fn cell_class_at(index: usize, passed: Option<usize>) -> String {
    let tone = cell_tone_of(index, passed);
    cn(&[CELL, cell_class_of(tone)])
}

fn figure_tone_of(is_all_green: bool) -> &'static str {
    if is_all_green {
        return "text-success-foreground";
    }
    "text-destructive-ink"
}

fn is_running_in(test_run: TestRun) -> bool {
    let is_failing = test_run == TestRun::Failing;
    let is_passing = test_run == TestRun::Passing;
    is_failing || is_passing
}

fn has_second_run_in(test_run: TestRun) -> bool {
    let is_passing = test_run == TestRun::Passing;
    let is_passed = test_run == TestRun::Passed;
    is_passing || is_passed
}

#[component]
fn ResultChip(test_run: TestRun) -> Element {
    if is_running_in(test_run) {
        return rsx! {
            Badge { variant: BadgeVariant::Secondary,
                Spinner { aria_hidden: "true", class: "[&_svg]:size-3" }
                "Running"
            }
        };
    }
    if test_run == TestRun::Failed {
        return rsx! {
            Badge { variant: BadgeVariant::Destructive, "1 failing" }
        };
    }
    if test_run == TestRun::Passed {
        return rsx! {
            Badge { variant: BadgeVariant::Success,
                DrawnCheck {
                    tone: DrawnCheckTone::Success,
                    entrance: DrawnCheckEntrance::Draw,
                    class: "size-3.5 [&_svg]:size-2.5",
                }
                "Passing"
            }
        };
    }
    rsx! {}
}

fn line_in_of(is_streaming: bool) -> &'static str {
    if is_streaming {
        return LINE_IN;
    }
    ""
}

/// The first run steps back once the second one starts, so the eye goes to
/// the new output.
fn standing_of(is_superseded: bool) -> &'static str {
    if is_superseded {
        return "opacity-55";
    }
    "opacity-100"
}

/// Only the run that streams draws again. Its lines land straight in the
/// log: nothing resizes it line by line.
#[component]
fn LogRun(
    lines: &'static [LogLine],
    is_streaming: bool,
    is_active: bool,
    is_superseded: bool,
) -> Element {
    let total = lines.len();
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, LOG_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);
    let visible = lines.iter().take(shown);
    let numbered = visible.enumerate();
    let run_class = cn(&[LOG_RUN, standing_of(is_superseded)]);
    let line_in = line_in_of(is_streaming);

    rsx! {
        div { class: run_class,
            for (index, line) in numbered {
                span {
                    key: "{index}",
                    class: cn(&[LOG_LINE, log_tone_of(line.tone), line_in]),
                    "{line.text}"
                }
            }
        }
    }
}

/// The result of each run of the tests, a cell per test, and their output.
#[component]
pub fn TestsView(test_run: TestRun, is_active: bool) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let passed = passed_of(test_run);
    let has_result = passed.is_some();
    let figure_count = passed.unwrap_or_default();
    let figure = figure_count as f64;
    let is_all_green = passed == Some(TEST_COUNT);
    let figure_class = cn(&[FIGURE, figure_tone_of(is_all_green)]);
    let run_key = run_key_of(test_run);
    let has_first_run = test_run != TestRun::NoRun;
    let has_second_run = has_second_run_in(test_run);
    let is_failing = test_run == TestRun::Failing;
    let is_passing = test_run == TestRun::Passing;

    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div { class: "flex min-h-8 items-center gap-2",
                    if !has_result {
                        p { class: "text-muted-foreground text-[13px]", "No result yet" }
                    }
                    if has_result {
                        p { class: "flex items-baseline gap-1.5",
                            MotionNumber { value: figure, class: figure_class }
                            span { class: "text-muted-foreground text-xs", "of {TEST_COUNT} tests pass" }
                        }
                    }
                    Swap { swap_key: run_key, class: "ms-auto",
                        ResultChip { test_run }
                    }
                }
                div { "aria-hidden": "true", class: "flex gap-1",
                    for index in 0..TEST_COUNT {
                        span {
                            key: "{index}",
                            class: cell_class_at(index, passed),
                        }
                    }
                }
            }
            div {
                role: "log",
                "aria-label": "Test output",
                "aria-live": "off",
                tabindex: "0",
                onmounted: move |event| follow.on_mounted(event),
                onscroll: move |event| follow.update_pinned(event),
                class: LOG,
                div {
                    class: "flex flex-col gap-3 p-3",
                    onresize: move |_| follow.follow(),
                    if !has_first_run {
                        p { class: "text-muted-foreground font-sans",
                            "The output of each run shows here"
                        }
                    }
                    if has_first_run {
                        LogRun {
                            lines: FAILING_RUN,
                            is_streaming: is_failing,
                            is_active,
                            is_superseded: has_second_run,
                        }
                    }
                    if has_second_run {
                        LogRun {
                            lines: PASSING_RUN,
                            is_streaming: is_passing,
                            is_active,
                            is_superseded: false,
                        }
                    }
                }
            }
        }
    }
}
