use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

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

fn cell_look() -> Look {
    Look::new()
        .h_1p5()
        .flex_1()
        .rounded_full()
        .transition(Moves::COLORS, 500, Curve::Default)
}

fn figure_look() -> Look {
    Look::new()
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
        .transition(Moves::COLORS, 500, Curve::Default)
}

fn log_line_look() -> Look {
    Look::new()
        .block()
        .using(|look, vars| look.min_h(vars.lh(1.0)))
        .whitespace_normal()
}

fn line_in_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn log_run_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .transition(Moves::OPACITY, 500, Curve::Default)
}

fn log_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .rounded(theme().radius_lg)
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.25))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn log_tone_of(tone: LogTone) -> Look {
    match tone {
        LogTone::Plain => Look::new().text_color(theme().foreground.opacity(0.85)),
        LogTone::Muted => Look::new().text_color(theme().muted_foreground),
        LogTone::Fail => Look::new().text_color(theme().destructive_ink),
        LogTone::Pass => Look::new().text_color(theme().success_foreground),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellTone {
    Idle,
    Pass,
    Fail,
}

fn cell_look_of(tone: CellTone) -> Look {
    match tone {
        CellTone::Idle => Look::new().bg(theme().foreground.opacity(0.15)),
        CellTone::Pass => Look::new().bg(theme().success),
        CellTone::Fail => Look::new().bg(theme().destructive),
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

fn cell_look_at(index: usize, passed: Option<usize>) -> Look {
    let tone = cell_tone_of(index, passed);
    cn([cell_look(), cell_look_of(tone)])
}

fn figure_tone_of(is_all_green: bool) -> Look {
    if is_all_green {
        return Look::new().text_color(theme().success_foreground);
    }
    Look::new().text_color(theme().destructive_ink)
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

struct ResultChip {
    key: Key,
    test_run: TestRun,
}

component!(ResultChip);

impl ResultChip {
    #[track_caller]
    pub fn new(test_run: TestRun) -> Self {
        Self {
            key: Key::here(),
            test_run,
        }
    }
}

impl RenderOnce for ResultChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { test_run, .. } = self;

        if is_running_in(test_run) {
            return Badge::new()
                .variant(BadgeVariant::Secondary)
                .child(
                    Spinner::new()
                        .look(Look::new().svg_look(|look| look.size_3()))
                        .data("aria-hidden", true),
                )
                .child("Running")
                .into_any_element();
        }
        if test_run == TestRun::Failed {
            return Badge::new()
                .variant(BadgeVariant::Destructive)
                .child("1 failing")
                .into_any_element();
        }
        if test_run == TestRun::Passed {
            return Badge::new()
                .variant(BadgeVariant::Success)
                .child(
                    DrawnCheck::new()
                        .look(Look::new().size_3p5().svg_look(|look| look.size_2p5()))
                        .tone(DrawnCheckTone::Success)
                        .entrance(DrawnCheckEntrance::Draw),
                )
                .child("Passing")
                .into_any_element();
        }
        Empty.into_any_element()
    }
}

fn line_in_of(is_streaming: bool) -> Look {
    if is_streaming {
        return line_in_look();
    }
    Look::new()
}

fn standing_of(is_superseded: bool) -> Look {
    if is_superseded {
        return Look::new().opacity(0.55);
    }
    Look::new().opacity(1.0)
}

struct LogRun {
    key: Key,
    lines: &'static [LogLine],
    is_streaming: bool,
    is_active: bool,
    is_superseded: bool,
}

component!(LogRun);

impl LogRun {
    #[track_caller]
    pub fn new(lines: &'static [LogLine]) -> Self {
        Self {
            key: Key::here(),
            lines,
            is_streaming: false,
            is_active: false,
            is_superseded: false,
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_superseded(mut self, is_superseded: bool) -> Self {
        self.is_superseded = is_superseded;
        self
    }
}

impl RenderOnce for LogRun {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lines,
            is_streaming,
            is_active,
            is_superseded,
            ..
        } = self;

        let total = lines.len();
        let is_running = is_streaming && is_active;
        let count = use_revealed_count(window, cx, total, is_running, LOG_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);
        let visible = lines.iter().take(shown);
        let numbered = visible.enumerate();
        let run_look = cn([log_run_look(), standing_of(is_superseded)]);
        let line_in = line_in_of(is_streaming);

        div().look(run_look).children(numbered.map(|(index, line)| {
            div()
                .id(index)
                .look(cn([
                    log_line_look(),
                    log_tone_of(line.tone),
                    line_in.clone(),
                ]))
                .child(line.text)
        }))
    }
}

pub struct TestsView {
    key: Key,
    test_run: TestRun,
    is_active: bool,
}

component!(TestsView);

#[allow(dead_code)]
impl TestsView {
    #[track_caller]
    pub fn new(test_run: TestRun) -> Self {
        Self {
            key: Key::here(),
            test_run,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for TestsView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            test_run,
            is_active,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let passed = passed_of(test_run);
        let has_result = passed.is_some();
        let figure_count = passed.unwrap_or_default();
        let figure = figure_count as f64;
        let is_all_green = passed == Some(TEST_COUNT);
        let own_figure_look = cn([figure_look(), figure_tone_of(is_all_green)]);
        let run_key = run_key_of(test_run);
        let has_first_run = test_run != TestRun::NoRun;
        let has_second_run = has_second_run_in(test_run);
        let is_failing = test_run == TestRun::Failing;
        let is_passing = test_run == TestRun::Passing;

        div()
            .look(Look::new().flex().min_h_0().flex_1().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().min_h_8().items_center().gap_2())
                            .when(!has_result, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("No result yet"),
                                )
                            })
                            .when(has_result, |parent| {
                                parent.child(
                                    div()
                                        .look(Look::new().flex().items_baseline().gap_1p5())
                                        .child(
                                            MotionNumber::new().look(own_figure_look).value(figure),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(format!("of {TEST_COUNT} tests pass")),
                                        ),
                                )
                            })
                            .child(
                                Swap::new()
                                    .look(Look::new().ml_auto())
                                    .swap_key(run_key)
                                    .content(move || ResultChip::new(test_run)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_1())
                            .data("aria-hidden", true)
                            .children(
                                (0..TEST_COUNT)
                                    .map(|index| div().id(index).look(cell_look_at(index, passed))),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(log_look())
                    .role(Role::Log)
                    .aria_label("Test output")
                    .tabindex(0)
                    .scroller(follow.container())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3().p_3())
                            .when(!has_first_run, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .font_family(FONT),
                                        )
                                        .child("The output of each run shows here"),
                                )
                            })
                            .when(has_first_run, |parent| {
                                parent.child(
                                    LogRun::new(FAILING_RUN)
                                        .is_streaming(is_failing)
                                        .is_active(is_active)
                                        .is_superseded(has_second_run),
                                )
                            })
                            .when(has_second_run, |parent| {
                                parent.child(
                                    LogRun::new(PASSING_RUN)
                                        .is_streaming(is_passing)
                                        .is_active(is_active)
                                        .is_superseded(false),
                                )
                            }),
                    )
                    .child(follow.probe()),
            )
    }
}
