use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::wash::Wash;

use super::data::{CUSTOMERS, Customer, Trend};

fn result_labels() -> Vec<String> {
    CUSTOMERS
        .iter()
        .map(|customer| customer.result.label.to_string())
        .collect::<Vec<String>>()
}

const PERCENT_SUFFIX: &str = "%";

const WORD_MS: i32 = 38;

fn fade_in_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .starting(|look| look.opacity(0.0))
}

fn arrival_of(is_streamed: bool) -> Option<Look> {
    if is_streamed {
        return Some(fade_in_look());
    }
    None
}

fn whole_quote_fade_of(is_streamed: bool, should_reduce_motion: bool) -> Option<Look> {
    if !should_reduce_motion {
        return None;
    }
    arrival_of(is_streamed)
}

impl PartialEq for Customer {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn trend_text(trend: Trend) -> &'static str {
    match trend {
        Trend::Down => "down",
        Trend::Up => "up",
    }
}

pub struct FeaturedResult {
    key: Key,
    customer: &'static Customer,
    position: i32,
    is_streamed: bool,
}

component!(FeaturedResult);

#[allow(dead_code)]
impl FeaturedResult {
    #[track_caller]
    pub fn new(customer: &'static Customer) -> Self {
        Self {
            key: Key::here(),
            customer,
            position: 0,
            is_streamed: false,
        }
    }

    pub fn position(mut self, position: i32) -> Self {
        self.position = position;
        self
    }

    pub fn is_streamed(mut self, is_streamed: bool) -> Self {
        self.is_streamed = is_streamed;
        self
    }
}

impl RenderOnce for FeaturedResult {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            customer,
            position,
            is_streamed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_up = customer.result.trend == Trend::Up;
        let is_word_by_word = is_streamed && !should_reduce_motion();
        let look = whole_quote_fade_of(is_streamed, should_reduce_motion());
        let number_value = u32::try_from(WORD_MS).unwrap_or_default();
        let look_2 = cn([
            Look::new().flex().items_center().gap_3(),
            arrival_of(is_streamed).unwrap_or_default(),
        ]);
        let number_value_2 = f64::from(customer.result.percent);
        let swap_key = trend_text(customer.result.trend);
        let labels = result_labels();
        let position_value = f64::from(position);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .grid()
                    .grid_cols(1)
                    .gap_8()
                    .rounded(theme().radius_2xl)
                    .p_6()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container(px(672.0), |look| look.p_8())
                    .at_container(px(768.0), |look| {
                        look.grid_columns(&[Track::Fr(1.0), Track::Rem(17.0)])
                            .gap_12()
                    })
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .child(Wash::new())
            .child(
                div()
                    .look(Look::new().flex().flex_col().justify_between().gap_8())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .text_lg()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .children_look(|look| look.col_start(1).row_start(1))
                                    .at_container(px(768.0), |look| {
                                        look.text_xl().line_height(rems(2.0))
                                    }),
                            )
                            .children(CUSTOMERS.iter().map(|candidate| {
                                div()
                                    .id(candidate.id)
                                    .look(Look::new().invisible())
                                    .data("aria-hidden", true)
                                    .child(candidate.long)
                            }))
                            .child(
                                div().id(customer.id).look(look.unwrap_or_default()).child(
                                    StreamedInk::new()
                                        .text(customer.long)
                                        .is_streaming(is_word_by_word)
                                        .word_ms(number_value),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .id(customer.id)
                            .look(look_2)
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_10())
                                    .seed(customer.person.name),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(customer.person.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(format!(
                                                "{}, {}",
                                                customer.person.role, customer.company
                                            )),
                                    ),
                            )
                            .child(
                                CompanyMark::new()
                                    .seed(customer.company)
                                    .size(CompanyMarkSize::Lg),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .flex_col()
                            .justify_between()
                            .gap_6()
                            .rounded(theme().radius_xl)
                            .p_5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("The number that moved"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(rems(3.0))
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(number_value_2)
                                    .suffix(PERCENT_SUFFIX),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        Swap::new()
                                            .look(
                                                Look::new().text_color(theme().success_foreground),
                                            )
                                            .swap_key(swap_key)
                                            .content(move || {
                                                Roots::new()
                                                    .when(is_up, |parent| {
                                                        parent.child(
                                                            TrendingUpIcon::new()
                                                                .look(Look::new().size_4()),
                                                        )
                                                    })
                                                    .when(!is_up, |parent| {
                                                        parent.child(
                                                            TrendingDownIcon::new()
                                                                .look(Look::new().size_4()),
                                                        )
                                                    })
                                            }),
                                    )
                                    .child(
                                        WordRoll::new()
                                            .text(customer.result.label)
                                            .labels(labels)
                                            .value(position_value),
                                    ),
                            ),
                    ),
            )
    }
}
