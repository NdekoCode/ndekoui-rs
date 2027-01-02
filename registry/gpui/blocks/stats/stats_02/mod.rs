pub mod data;
pub mod score_card;
pub mod score_ring;

use gpui::Role;
use ndekoui_gpui::icons::TrendingUpIcon;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::in_dark;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{RESULTS, Result, ResultId, SECTION};
use self::score_card::ScoreCard;

const ARRIVES_AFTER_MS: i32 = 500;

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

impl PartialEq for Result {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn result_id_text(result_id: ResultId) -> &'static str {
    match result_id {
        ResultId::Handoff => "handoff",
        ResultId::Reply => "reply",
        ResultId::Hours => "hours",
    }
}

struct ResultItem {
    key: Key,
    result: &'static Result,
    is_rolled: bool,
}

component!(ResultItem);

impl ResultItem {
    #[track_caller]
    pub fn new(result: &'static Result) -> Self {
        Self {
            key: Key::here(),
            result,
            is_rolled: false,
        }
    }

    pub fn is_rolled(mut self, is_rolled: bool) -> Self {
        self.is_rolled = is_rolled;
        self
    }
}

impl RenderOnce for ResultItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            result, is_rolled, ..
        } = self;

        let number_value = shown_of(is_rolled, result.value);
        let format = NumberFormatOptions {
            minimum_fraction_digits: Some(u8::try_from(result.fraction_digits).unwrap_or_default()),
            maximum_fraction_digits: Some(u8::try_from(result.fraction_digits).unwrap_or_default()),
            ..NumberFormatOptions::new()
        };
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_5(),
            )
            .child(
                div().look(Look::new().flex()).child(
                    MotionNumber::new()
                        .look(
                            Look::new()
                                .text_size(rems(2.25))
                                .line_height(rems(2.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .at_container(px(672.0), |look| {
                                    look.text_size(rems(3.0)).line_height(relative(1.0))
                                }),
                        )
                        .value(number_value)
                        .format(format)
                        .suffix(result.suffix),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(result.label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(result.compare),
                    ),
            )
    }
}

pub struct Stats02 {
    key: Key,
}

component!(Stats02);
ndekoui_gpui::default_new!(Stats02);

#[allow(dead_code)]
impl Stats02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Stats02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        in_dark(DarkSection { key: Key::here() })
    }
}

struct DarkSection {
    key: Key,
}

component!(DarkSection);

impl RenderOnce for DarkSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_arrived = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![AutoplayStep::new(f64::from(ARRIVES_AFTER_MS), {
                let has_arrived = has_arrived.clone();
                move || has_arrived.set(true)
            })],
            AutoplayOptions::new().on_reset({
                let has_arrived = has_arrived.clone();
                move || has_arrived.set(false)
            }),
        );
        let is_autoplaying = use_memo(window, cx, {
            let autoplay = autoplay.clone();
            move || autoplay.is_autoplaying()
        });
        let restart = {
            let autoplay = autoplay.clone();
            move || autoplay.restart()
        };
        let is_taken_over = !is_autoplaying();
        let is_rolled = has_arrived() || is_taken_over;
        let can_replay = is_rolled && !should_reduce_motion();
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_12()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(TrendingUpIcon::new().look(Look::new().size_4()))
                                    .child(SECTION.label),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay(move |_| restart())
                                            .label("Replay"),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .items_center()
                                    .gap_12()
                                    .at_container(px(896.0), |look| {
                                        look.grid_columns(&[Track::Fr(1.0), Track::Rem(18.0)])
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_10())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .max_w(rems(48.0))
                                                    .text_3xl()
                                                    .line_height(rems(2.25))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(672.0), |look| {
                                                        look.text_size(rems(3.0))
                                                            .line_height(relative(1.0))
                                                    }),
                                            )
                                            .child(SECTION.mission),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .grid()
                                                    .gap_3()
                                                    .at_container(px(672.0), |look| {
                                                        look.grid_cols(3)
                                                    }),
                                            )
                                            .role(Role::List)
                                            .children(RESULTS.iter().map(|result| {
                                                ResultItem::new(result)
                                                    .key(result_id_text(result.id))
                                                    .is_rolled(is_rolled)
                                            })),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(SECTION.note),
                                    ),
                            )
                            .child(ScoreCard::new().is_rolled(is_rolled)),
                    ),
            )
            .child(autoplay.probe())
    }
}
