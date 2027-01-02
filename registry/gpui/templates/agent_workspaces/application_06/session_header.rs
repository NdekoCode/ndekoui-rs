use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::step_seed_of;
use super::session::{StepStatus, Turn, TurnStage};

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const FIXED_WORDS: [&str; 7] = [
    "Ready",
    "Working",
    "Thinking",
    "Waiting on you",
    "Answering",
    "Done",
    "Done",
];

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn running_title_of(turn: &Turn) -> &'static str {
    let mut steps = turn.steps.iter();
    let running = steps.find(|run| run.status == StepStatus::Running);
    let Some(running) = running else {
        return "Working";
    };
    let seed = step_seed_of(running.id);
    seed.title
}

pub fn status_word_of(turn: Option<&Turn>) -> &'static str {
    let Some(turn) = turn else {
        return "Ready";
    };
    match turn.stage {
        TurnStage::Working => running_title_of(turn),
        TurnStage::Thinking => "Thinking",
        TurnStage::Asking => "Waiting on you",
        TurnStage::Answering => "Answering",
        TurnStage::Done | TurnStage::Declined => "Done",
    }
}

fn words_with(status_word: &str) -> Vec<String> {
    let fixed = FIXED_WORDS.map(String::from);
    let mut words = Vec::from(fixed);
    words.push(status_word.to_string());
    words
}

fn dot_tone_of(stage: Option<TurnStage>) -> Look {
    match stage {
        None => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        Some(TurnStage::Asking) => Look::new().bg(theme().warning),
        Some(TurnStage::Done | TurnStage::Declined) => Look::new().bg(theme().success),
        Some(_) => Look::new().bg(theme().info),
    }
}

fn pulse_of(stage: Option<TurnStage>) -> Look {
    match stage {
        Some(TurnStage::Thinking | TurnStage::Working | TurnStage::Answering) => {
            Look::new().animate(Animation::Pulse)
        }
        _ => Look::new(),
    }
}

pub struct SessionHeader {
    key: Key,
    title: &'static str,
    stage: Option<TurnStage>,
    status_word: &'static str,
    cost_usd: f64,
    has_sheet: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_sessions: EventHandler<()>,
}

component!(SessionHeader);
ndekoui_gpui::default_new!(SessionHeader);

#[allow(dead_code)]
impl SessionHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            stage: None,
            status_word: "",
            cost_usd: 0.0,
            has_sheet: false,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_open_sessions: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn stage(mut self, stage: Option<TurnStage>) -> Self {
        self.stage = stage;
        self
    }

    pub fn status_word(mut self, status_word: &'static str) -> Self {
        self.status_word = status_word;
        self
    }

    pub fn cost_usd(mut self, cost_usd: f64) -> Self {
        self.cost_usd = cost_usd;
        self
    }

    pub fn has_sheet(mut self, has_sheet: bool) -> Self {
        self.has_sheet = has_sheet;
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

    pub fn on_open_sessions(mut self, on_open_sessions: impl Fn(()) + 'static) -> Self {
        self.on_open_sessions = Callback::new(on_open_sessions);
        self
    }
}

impl RenderOnce for SessionHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            stage,
            status_word,
            cost_usd,
            has_sheet,
            can_replay,
            on_replay,
            on_open_sessions,
            ..
        } = self;

        let own_dot_look = cn([dot_look(), dot_tone_of(stage), pulse_of(stage)]);

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_3()
                    .py_2p5()
                    .at_container(px(576.0), |look| look.px_4()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_40()
                            .flex_1()
                            .items_center()
                            .gap_2(),
                    )
                    .when(has_sheet, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .data("sidebar-open", true)
                                .aria_label("Open the sessions")
                                .aria_haspopup("dialog")
                                .on_click(move |_| on_open_sessions.call(()))
                                .child(MenuIcon::new()),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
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
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(own_dot_look).data("aria-hidden", true))
                                    .child(
                                        WordRoll::new()
                                            .text(status_word)
                                            .labels(words_with(status_word)),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(move |event| on_replay.call(event))
                            .label("Replay"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child("Cost of this session"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .value(cost_usd)
                                    .format(COST_FORMAT),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child("Illustrative"),
                            ),
                    ),
            )
    }
}
