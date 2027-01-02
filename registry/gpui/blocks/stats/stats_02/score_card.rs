use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::wash::{Wash, WashShape};

use super::data::SCORE;
use super::score_ring::ScoreRing;

const MAX_SCORE: i32 = 100;

fn shown_of(is_rolled: bool) -> i32 {
    if is_rolled {
        return SCORE.value;
    }
    0
}

pub struct ScoreCard {
    key: Key,
    is_rolled: bool,
}

component!(ScoreCard);
ndekoui_gpui::default_new!(ScoreCard);

#[allow(dead_code)]
impl ScoreCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_rolled: false,
        }
    }

    pub fn is_rolled(mut self, is_rolled: bool) -> Self {
        self.is_rolled = is_rolled;
        self
    }
}

impl RenderOnce for ScoreCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_rolled, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let score = shown_of(is_rolled);
        let aria_label = format!("{}: {} out of {MAX_SCORE}", SCORE.title, SCORE.value);
        let should_reduce_motion_2 = should_reduce_motion();
        let score_value = f64::from(score);
        div()
            .look(
                Look::new()
                    .surface_brand()
                    .relative()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w_72()
                    .rotate(-3.0)
                    .flex_col()
                    .gap_5()
                    .rounded(theme().radius_2xl)
                    .p_5()
                    .at_container(px(896.0), |look| look.mx_0()),
            )
            .role(Role::Article)
            .aria_label(aria_label)
            .child(Wash::new().shape(WashShape::Top))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(SCORE.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SCORE.period),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        ScoreRing::new()
                            .score(score)
                            .max(MAX_SCORE)
                            .should_reduce_motion(should_reduce_motion_2)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .line_height(relative(1.0)),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_size(rems(2.25))
                                                    .line_height(rems(2.5))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(score_value),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mt_1()
                                                    .text_size(px(11.0)),
                                            )
                                            .child(format!("out of {MAX_SCORE}")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SCORE.caption),
                    ),
            )
    }
}
