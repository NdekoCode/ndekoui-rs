use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn result_chip(test_run: TestRun) -> AnyView {
    if is_running_in(test_run) {
        return view! {
            <Badge variant=BadgeVariant::Secondary>
                <Spinner attr:aria-hidden="true" class="[&_svg]:size-3" />
                "Running"
            </Badge>
        }
        .into_any();
    }
    if test_run == TestRun::Failed {
        return view! { <Badge variant=BadgeVariant::Destructive>"1 failing"</Badge> }.into_any();
    }
    if test_run == TestRun::Passed {
        return view! {
            <Badge variant=BadgeVariant::Success>
                <DrawnCheck
                    tone=DrawnCheckTone::Success
                    entrance=DrawnCheckEntrance::Draw
                    class="size-3.5 [&_svg]:size-2.5"
                />
                "Passing"
            </Badge>
        }
        .into_any();
    }
    ().into_any()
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

fn numbered(lines: &'static [LogLine], shown: usize) -> Vec<(usize, LogLine)> {
    let visible = lines.iter().copied().take(shown);
    visible.enumerate().collect()
}

/// Only the run that streams draws again. Its lines land straight in the
/// log: nothing resizes it line by line.
#[component]
fn LogRun(
    lines: &'static [LogLine],
    #[prop(into)] is_streaming: Signal<bool>,
    is_active: Signal<bool>,
    #[prop(into)] is_superseded: Signal<bool>,
) -> impl IntoView {
    let total = lines.len();
    let is_running = Signal::derive(move || is_streaming.get() && is_active.get());
    let count = use_revealed_count(Signal::stored(total), is_running, Signal::stored(LOG_MS), 1);
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));
    let visible = move || numbered(lines, shown.get());
    let run_class = move || cn(&[LOG_RUN, standing_of(is_superseded.get())]);

    view! {
        <div class=run_class>
            <For each=visible key=|(index, _)| *index let:entry>
                <span class=move || {
                    cn(&[LOG_LINE, log_tone_of(entry.1.tone), line_in_of(is_streaming.get())])
                }>{entry.1.text}</span>
            </For>
        </div>
    }
}

/// The result of each run of the tests, a cell per test, and their output.
#[component]
pub fn TestsView(
    #[prop(into)] test_run: Signal<TestRun>,
    #[prop(into)] is_active: Signal<bool>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let passed = Memo::new(move |_| passed_of(test_run.get()));
    let has_result = move || passed.get().is_some();
    let has_no_result = move || passed.get().is_none();
    let figure = Signal::derive(move || {
        let count = passed.get().unwrap_or_default();
        count as f64
    });
    let figure_class = move || {
        let is_all_green = passed.get() == Some(TEST_COUNT);
        cn(&[FIGURE, figure_tone_of(is_all_green)])
    };
    let run_key = Signal::derive(move || run_key_of(test_run.get()).to_string());
    let has_first_run = move || test_run.get() != TestRun::NoRun;
    let has_no_first_run = move || test_run.get() == TestRun::NoRun;
    let has_second_run = Signal::derive(move || has_second_run_in(test_run.get()));
    let is_failing = Signal::derive(move || test_run.get() == TestRun::Failing);
    let is_passing = Signal::derive(move || test_run.get() == TestRun::Passing);
    let cells = move || {
        let views = (0..TEST_COUNT).map(move |index| {
            let cell_class = move || {
                let tone = cell_tone_of(index, passed.get());
                cn(&[CELL, cell_class_of(tone)])
            };
            view! { <span class=cell_class></span> }
        });
        views.collect_view()
    };

    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-3">
            <div class="flex flex-col gap-2">
                <div class="flex min-h-8 items-center gap-2">
                    <Show when=has_no_result>
                        <p class="text-muted-foreground text-[13px]">"No result yet"</p>
                    </Show>
                    <Show when=has_result>
                        <p class="flex items-baseline gap-1.5">
                            <MotionNumber value=figure class=Signal::derive(figure_class) />
                            <span class="text-muted-foreground text-xs">
                                "of " {TEST_COUNT} " tests pass"
                            </span>
                        </p>
                    </Show>
                    <Swap swap_key=run_key class="ms-auto">
                        {move || result_chip(test_run.get())}
                    </Swap>
                </div>
                <div aria-hidden="true" class="flex gap-1">
                    {cells}
                </div>
            </div>
            <div
                node_ref=follow.scroller
                role="log"
                aria-label="Test output"
                aria-live="off"
                tabindex="0"
                on:scroll=move |_| follow.update_pinned()
                class=LOG
            >
                <div node_ref=follow.content.node() class="flex flex-col gap-3 p-3">
                    <Show when=has_no_first_run>
                        <p class="text-muted-foreground font-sans">
                            "The output of each run shows here"
                        </p>
                    </Show>
                    <Show when=has_first_run>
                        <LogRun
                            lines=FAILING_RUN
                            is_streaming=is_failing
                            is_active=is_active
                            is_superseded=has_second_run
                        />
                    </Show>
                    <Show when=move || has_second_run.get()>
                        <LogRun
                            lines=PASSING_RUN
                            is_streaming=is_passing
                            is_active=is_active
                            is_superseded=false
                        />
                    </Show>
                </div>
            </div>
        </div>
    }
}
