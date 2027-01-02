use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    CallStatus, RunSnapshot, RunStatus, format_duration, format_tokens,
};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::agent_parts::CostFigure;
use super::data::{BRAND_NAME, RUN_ID, RUN_NOTE, RUN_TITLE};
use super::model::{is_run_live, run_now_of};

const STATUS_ORDER: [RunStatus; 6] = [
    RunStatus::Idle,
    RunStatus::Running,
    RunStatus::Waiting,
    RunStatus::Done,
    RunStatus::Failed,
    RunStatus::Cancelled,
];

const CLOCK_MS: u64 = 250;

const CONDENSE_AFTER_PX: f64 = 48.0;

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn slim_look() -> Look {
    Look::new()
        .bg(theme().card)
        .hairline_b()
        .border_color(theme().border)
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
}

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Ready",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
        RunStatus::Cancelled => "Stopped",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn status_dot_of(status: RunStatus) -> Look {
    match status {
        RunStatus::Idle => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        RunStatus::Running => Look::new().bg(theme().info),
        RunStatus::Waiting => Look::new().bg(theme().warning),
        RunStatus::Done => Look::new().bg(theme().success),
        RunStatus::Failed => Look::new().bg(theme().destructive),
        RunStatus::Cancelled => Look::new().bg(theme().muted_foreground.opacity(0.45)),
    }
}

fn slim_tone_of(is_condensed: bool) -> Look {
    if is_condensed {
        return Look::new().translate_y(px(0.0)).opacity(1.0);
    }
    Look::new().translate_y(relative(-1.0)).opacity(0.0)
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn elapsed_text_of(run: &RunSnapshot, now: f64) -> String {
    let Some(started_at) = run.started_at else {
        return "0.0s".to_string();
    };
    let end = run.ended_at.unwrap_or_else(|| run_now_of(run, now));
    let since = end - started_at;
    let elapsed = since.max(0.0);
    format_duration(elapsed)
}

fn calls_done_of(run: &RunSnapshot) -> usize {
    let done = run
        .calls
        .iter()
        .filter(|call| call.status == CallStatus::Done);
    done.count()
}

fn tokens_of(run: &RunSnapshot) -> String {
    let tokens = run.usage.input_tokens + run.usage.output_tokens;
    format_tokens(tokens)
}

struct RunElapsed {
    key: Key,
    run: RunSnapshot,
}

component!(RunElapsed);

impl RunElapsed {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for RunElapsed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let is_live = is_run_live(&run);
        let now = use_now(window, cx, CLOCK_MS, is_live);
        let text = elapsed_text_of(&run, now());
        div().look(Look::new().tabular()).child(text)
    }
}

struct StatusPill {
    key: Key,
    status: RunStatus,
}

component!(StatusPill);

impl StatusPill {
    #[track_caller]
    pub fn new(status: RunStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusPill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let word = status_word_of(status);
        let own_dot_look = cn([dot_look(), status_dot_of(status)]);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .h_7()
                    .items_center()
                    .gap_2()
                    .rounded_full()
                    .px_3()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(div().look(own_dot_look).data("aria-hidden", true))
            .child(WordRoll::new().text(word).labels(status_words()))
    }
}

struct Figure {
    key: Key,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for Figure {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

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
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .children(children),
            )
    }
}

pub struct SlimBar {
    key: Key,
    run: RunSnapshot,
    is_condensed: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
}

component!(SlimBar);

#[allow(dead_code)]
impl SlimBar {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            is_condensed: false,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
        }
    }

    pub fn is_condensed(mut self, is_condensed: bool) -> Self {
        self.is_condensed = is_condensed;
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }
}

impl RenderOnce for SlimBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            is_condensed,
            can_replay,
            on_replay,
            ..
        } = self;

        let bar_look = cn([slim_look(), slim_tone_of(is_condensed)]);
        let own_dot_look = cn([dot_look(), status_dot_of(run.status)]);
        let cost = run.usage.cost_usd;
        div().look(Look::new().sticky().top_0().z(10).h_0()).child(
            html::tag()
                .look(bar_look)
                .inert(inert_of(!is_condensed).is_some())
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .h_12()
                                .w_full()
                                .max_w(rems(90.0))
                                .items_center()
                                .gap_3()
                                .px_3()
                                .at_container(px(576.0), |look| look.px_5()),
                        )
                        .child(div().look(own_dot_look).data("aria-hidden", true))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(RUN_TITLE),
                        )
                        .when(is_condensed, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .hidden()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .at_container(px(448.0), |look| look.flex()),
                                    )
                                    .child(RunElapsed::new(run.clone()))
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child("·"),
                                    )
                                    .child(CostFigure::new().usd(cost)),
                            )
                        })
                        .child(
                            ReplayButton::new()
                                .is_shown(can_replay)
                                .on_replay(move |event| on_replay.call(event))
                                .label("Replay"),
                        ),
                ),
        )
    }
}

pub fn is_condensed_at(scroll_top: f64) -> bool {
    scroll_top > CONDENSE_AFTER_PX
}

pub struct PageHeader {
    key: Key,
    run: RunSnapshot,
    can_replay: bool,
    on_replay: EventHandler<()>,
}

component!(PageHeader);

#[allow(dead_code)]
impl PageHeader {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
        }
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            can_replay,
            on_replay,
            ..
        } = self;

        let cost = run.usage.cost_usd;
        let tokens = tokens_of(&run);
        let calls_done = calls_done_of(&run);
        let calls_word = count_of(run.calls.len(), "call", None);
        html::tag()
            .data("operations-top", true)
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .pt_5()
                    .at_container(px(768.0), |look| look.pt_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        CompanyMark::new()
                                            .seed(BRAND_NAME)
                                            .size(CompanyMarkSize::Sm),
                                    )
                                    .child(BRAND_NAME)
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child("/"),
                                    )
                                    .child("Agent operations"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(768.0), |look| {
                                                look.text_2xl().line_height(rems(2.0))
                                            }),
                                    )
                                    .child(RUN_TITLE),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .gap_y_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(Look::new().font_family(MONO)).child(RUN_ID))
                                    .child(div().child(RUN_NOTE))
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                ReplayButton::new()
                                    .is_shown(can_replay)
                                    .on_replay(move |event| on_replay.call(event))
                                    .label("Replay"),
                            )
                            .child(StatusPill::new(run.status)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_x_6()
                            .gap_y_3()
                            .at_container(px(576.0), |look| look.grid_cols(4)),
                    )
                    .child(
                        Figure::new()
                            .label("Elapsed")
                            .child(RunElapsed::new(run.clone())),
                    )
                    .child(
                        Figure::new()
                            .label("Spent")
                            .child(CostFigure::new().usd(cost)),
                    )
                    .child(Figure::new().label("Tokens").child(tokens))
                    .child(
                        Figure::new()
                            .label("Calls")
                            .child(format!("{calls_done} of {calls_word}")),
                    ),
            )
    }
}
