use gpui::{Empty, Role};
use ndekoui_gpui::icons::{ListChecksIcon, LoaderIcon, MinusIcon};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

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

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

fn section_title_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

fn mark_box_look() -> Look {
    Look::new()
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
}

fn plan_title_look() -> Look {
    Look::new().min_w_0().flex_1().truncate()
}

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

fn title_tone_of(status: StepStatus) -> Look {
    if status == StepStatus::Skipped {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through();
    }
    if status == StepStatus::Upcoming {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new()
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

struct SkippedMark {
    key: Key,
}

component!(SkippedMark);

impl SkippedMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SkippedMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(mark_box_look())
            .child(MinusIcon::new().look(Look::new().text_color(theme().muted_foreground).size_4()))
            .child(div().look(Look::new().sr_only()).child("Skipped"))
    }
}

struct StepMark {
    key: Key,
    status: StepStatus,
}

component!(StepMark);

impl StepMark {
    #[track_caller]
    pub fn new(status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StepMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        if status == StepStatus::Upcoming {
            return div()
                .look(mark_box_look())
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().muted_foreground.opacity(0.4))
                            .size_1p5()
                            .rounded_full(),
                    ),
                )
                .child(div().look(Look::new().sr_only()).child("To do"))
                .into_any_element();
        }
        if status == StepStatus::Skipped {
            return SkippedMark::new().into_any_element();
        }
        CallStatusMark::new()
            .status(step_mark_status_of(status))
            .into_any_element()
    }
}

struct PlanClock {
    key: Key,
    run: PlanRun,
}

component!(PlanClock);

impl PlanClock {
    #[track_caller]
    pub fn new(run: PlanRun) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for PlanClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        if run.status == StepStatus::Running {
            return LiveDuration::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .w_10()
                        .flex_shrink_0()
                        .text_right()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .item(timespan_of(run))
                .is_running(true)
                .into_any_element();
        }
        if run.status == StepStatus::Done {
            let ended_at = run.ended_at.unwrap_or(0.0);
            let elapsed = elapsed_of(timespan_of(run), ended_at);
            let duration = format_duration(elapsed);
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .w_10()
                        .flex_shrink_0()
                        .text_right()
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(duration)
                .into_any_element();
        }
        Empty.into_any_element()
    }
}

struct PlanSection {
    key: Key,
    plan: Vec<PlanRun>,
    stage: Stage,
}

component!(PlanSection);

impl PlanSection {
    #[track_caller]
    pub fn new(plan: Vec<PlanRun>, stage: Stage) -> Self {
        Self {
            key: Key::here(),
            plan,
            stage,
        }
    }
}

impl RenderOnce for PlanSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan, stage, .. } = self;

        let count = plan.len();
        let is_empty = count == 0;
        let is_thinking = stage == Stage::Thinking;
        let is_planning = is_empty && is_thinking;
        let done_count = done_count_of(&plan);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(cn([
                        section_title_look(),
                        Look::new().flex().items_center().gap_1p5(),
                    ]))
                    .child("Plan")
                    .when(!is_empty, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().tabular())
                                .child(format!("{done_count} of {count}")),
                        )
                    }),
            )
            .when(is_planning, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .h_8()
                                .items_center()
                                .gap_2()
                                .text_size(px(13.0)),
                        )
                        .child(
                            LoaderIcon::new().look(Look::new().size_4().animate(Animation::Spin)),
                        )
                        .child("Making a plan"),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Plan")
                    .children(plan.into_iter().map(|run| {
                        div()
                            .id(run.id.key())
                            .look(
                                Look::new()
                                    .flex()
                                    .h_8()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .transition(Moves::OPACITY, 300, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(StepMark::new(run.status))
                            .child(
                                div()
                                    .look(cn([plan_title_look(), title_tone_of(run.status)]))
                                    .child(plan_seed_of(run.id).title),
                            )
                            .child(PlanClock::new(run))
                    })),
            )
    }
}

struct CallRow {
    key: Key,
    call: CallRun,
}

component!(CallRow);

impl CallRow {
    #[track_caller]
    pub fn new(call: CallRun) -> Self {
        Self {
            key: Key::here(),
            call,
        }
    }
}

impl RenderOnce for CallRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, .. } = self;

        let seed = call_seed_of(call.id);
        let total = seed.input_tokens + seed.output_tokens;
        let tokens = format_tokens(f64::from(total));
        let is_skipped = call.status == CallRunStatus::Skipped;
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .py_1()
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                BrandTile::new()
                    .brand(seed.brand)
                    .size(BrandTileSize::Lg)
                    .title(seed.product),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .line_height(relative(1.25)),
                    )
                    .child(
                        div()
                            .look(Look::new().truncate().text_size(px(13.0)))
                            .child(seed.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{}, {tokens} tokens", seed.product)),
                    ),
            )
            .map(|parent| {
                if is_skipped {
                    return parent.child(SkippedMark::new());
                }
                parent.child(CallStatusMark::new().status(call_mark_status_of(call.status)))
            })
    }
}

struct CallsSection {
    key: Key,
    calls: Vec<CallRun>,
}

component!(CallsSection);

impl CallsSection {
    #[track_caller]
    pub fn new(calls: Vec<CallRun>) -> Self {
        Self {
            key: Key::here(),
            calls,
        }
    }
}

impl RenderOnce for CallsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { calls, .. } = self;

        let count = calls.len();
        let is_empty = count == 0;
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        cn([
                            section_title_look(),
                            Look::new().flex().items_center().gap_1p5(),
                        ]),
                    )
                    .child("Calls")
                    .when(
                        !is_empty,
                        |parent| {
                            parent
                                .child(
                                    div().look(Look::new().tabular()).child(count.to_string()),
                                )
                        },
                    ),
            )
            .when(
                is_empty,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(
                                    "The tools the assistant uses are listed here, with what each one cost in tokens.",
                                ),
                        )
                },
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Tool calls")
                    .children(
                        calls
                            .into_iter()
                            .map(|call| CallRow::new(call).key(call.id.key())),
                    ),
            )
    }
}

struct UsageSection {
    key: Key,
    tokens: Tokens,
    cost_usd: f64,
    model: ModelId,
}

component!(UsageSection);

impl UsageSection {
    #[track_caller]
    pub fn new(tokens: Tokens, model: ModelId) -> Self {
        Self {
            key: Key::here(),
            tokens,
            cost_usd: 0.0,
            model,
        }
    }

    pub fn cost_usd(mut self, cost_usd: f64) -> Self {
        self.cost_usd = cost_usd;
        self
    }
}

impl RenderOnce for UsageSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tokens,
            cost_usd,
            model,
            ..
        } = self;

        let total = tokens.input + tokens.output;
        let used = f64::from(total) * 100.0;
        let context_share = used / f64::from(CONTEXT_LIMIT);
        let option = model_of(model);
        let tokens_in = format_tokens(f64::from(tokens.input));
        let tokens_out = format_tokens(f64::from(tokens.output));
        let total_line = format_tokens(f64::from(total));
        let limit_line = format_tokens(f64::from(CONTEXT_LIMIT));
        div()
            .look(Look::new().flex().flex_col().gap_2p5())
            .child(div().look(section_title_look()).child("Usage"))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_end().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Cost"),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(cost_usd)
                                            .format(COST_FORMAT),
                                    ),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child("Illustrative"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(2)
                                    .gap_3()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Tokens in"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(tokens_in),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Tokens out"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(tokens_out),
                                    ),
                            ),
                    )
                    .child(
                        Progress::new()
                            .value(context_share)
                            .aria_label("Context window used"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(format!("{total_line} of {limit_line} context")))
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(
                                        BrandTile::new()
                                            .brand(option.brand)
                                            .size(BrandTileSize::Sm),
                                    )
                                    .child(option.name),
                            ),
                    ),
            )
    }
}

pub struct RunDetails {
    key: Key,
    stage: Stage,
    plan: Vec<PlanRun>,
    calls: Vec<CallRun>,
    tokens: Tokens,
    cost_usd: f64,
    run_model: ModelId,
    has_run: bool,
    empty_line: &'static str,
    look: Look,
}

component!(RunDetails);

#[allow(dead_code)]
impl RunDetails {
    #[track_caller]
    pub fn new(
        stage: Stage,
        plan: Vec<PlanRun>,
        calls: Vec<CallRun>,
        tokens: Tokens,
        run_model: ModelId,
    ) -> Self {
        Self {
            key: Key::here(),
            stage,
            plan,
            calls,
            tokens,
            cost_usd: 0.0,
            run_model,
            has_run: false,
            empty_line: "",
            look: Look::new(),
        }
    }

    pub fn cost_usd(mut self, cost_usd: f64) -> Self {
        self.cost_usd = cost_usd;
        self
    }

    pub fn has_run(mut self, has_run: bool) -> Self {
        self.has_run = has_run;
        self
    }

    pub fn empty_line(mut self, empty_line: &'static str) -> Self {
        self.empty_line = empty_line;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for RunDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            stage,
            plan,
            calls,
            tokens,
            cost_usd,
            run_model,
            has_run,
            empty_line,
            look,
            ..
        } = self;

        let status = status_word_of(stage);
        div()
            .look(cn([Look::new().flex().min_h_0().flex_col().gap_4(), look]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_md),
                            )
                            .data("aria-hidden", true)
                            .child(ListChecksIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Run details"),
                            )
                            .when(has_run, |parent| {
                                parent.child(
                                    Swap::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .swap_key(status)
                                        .content(move || status),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1p5()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_5()
                            .overflow_y_scroll()
                            .px_1p5(),
                    )
                    .map(|parent| {
                        if has_run {
                            return parent
                                .child(PlanSection::new(plan, stage))
                                .child(CallsSection::new(calls))
                                .child(UsageSection::new(tokens, run_model).cost_usd(cost_usd));
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0))
                                        .line_height(relative(1.625)),
                                )
                                .child(empty_line),
                        )
                    }),
            )
    }
}
