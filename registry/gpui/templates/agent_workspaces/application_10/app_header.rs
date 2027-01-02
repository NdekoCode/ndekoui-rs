use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{MODEL, WORKSPACE};
use super::session::Stage;

const STATUS_WORDS: [&str; 8] = [
    "Ready",
    "Researching",
    "Answering",
    "Answered",
    "Waiting on you",
    "Sharing",
    "Done",
    "Done",
];

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn status_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ready",
        Stage::Researching => "Researching",
        Stage::Answering => "Answering",
        Stage::Answered => "Answered",
        Stage::Asking => "Waiting on you",
        Stage::Sharing => "Sharing",
        Stage::Shared | Stage::Kept => "Done",
    }
}

fn status_dot_of(stage: Stage) -> Look {
    match stage {
        Stage::Idle => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        Stage::Asking => Look::new().bg(theme().warning),
        Stage::Shared | Stage::Kept => Look::new().bg(theme().success),
        Stage::Researching | Stage::Answering | Stage::Answered | Stage::Sharing => {
            Look::new().bg(theme().info)
        }
    }
}

fn pulse_of(stage: Stage) -> Look {
    match stage {
        Stage::Researching | Stage::Answering | Stage::Sharing => {
            Look::new().animate(Animation::Pulse)
        }
        _ => Look::new(),
    }
}

pub struct AppHeader {
    key: Key,
    stage: Stage,
    cost_usd: f64,
    is_memo_being_written: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_memo: EventHandler<()>,
}

component!(AppHeader);

#[allow(dead_code)]
impl AppHeader {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
            cost_usd: 0.0,
            is_memo_being_written: false,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_open_memo: Callback::new(|_| {}),
        }
    }

    pub fn cost_usd(mut self, cost_usd: f64) -> Self {
        self.cost_usd = cost_usd;
        self
    }

    pub fn is_memo_being_written(mut self, is_memo_being_written: bool) -> Self {
        self.is_memo_being_written = is_memo_being_written;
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

    pub fn on_open_memo(mut self, on_open_memo: impl Fn(()) + 'static) -> Self {
        self.on_open_memo = Callback::new(on_open_memo);
        self
    }
}

impl RenderOnce for AppHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            stage,
            cost_usd,
            is_memo_being_written,
            can_replay,
            on_replay,
            on_open_memo,
            ..
        } = self;

        let own_dot_look = cn([dot_look(), status_dot_of(stage), pulse_of(stage)]);

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_4()
                    .py_2p5(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_40()
                            .flex_1()
                            .items_center()
                            .gap_2p5(),
                    )
                    .child(
                        CompanyMark::new()
                            .seed(WORKSPACE.name)
                            .size(CompanyMarkSize::Lg),
                    )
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
                                html::sentence()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(WORKSPACE.name)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child(format!(" / {}", WORKSPACE.space)),
                                    ),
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
                                            .text(status_word_of(stage))
                                            .labels(status_words()),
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
                            .child(BrandTile::new().brand(MODEL.brand))
                            .child(
                                div()
                                    .look(Look::new().sr_only().at_container(px(384.0), |look| {
                                        look.relative()
                                            .w_auto()
                                            .h_auto()
                                            .overflow_visible()
                                            .visible()
                                    }))
                                    .child(MODEL.name),
                            ),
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
                            .child(div().look(Look::new().sr_only()).child("Cost of this run"))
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
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .data("memo-open", true)
                            .aria_haspopup("dialog")
                            .on_click(move |_| on_open_memo.call(()))
                            .when(is_memo_being_written, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new().bg(theme().info).size_1p5().rounded_full(),
                                        )
                                        .data("aria-hidden", true),
                                )
                            })
                            .child("Memo"),
                    ),
            )
    }
}
