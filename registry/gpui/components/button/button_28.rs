use ndekoui_gpui::icons::{ChevronDownIcon, ChevronUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize};

const BASE_SCORE: i32 = 235;

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l_full())
        .last(|look| look.rounded_r_full())
        .hover(|look| {
            look.when_data("aria-pressed", |look| {
                look.bg(mix(black(), theme().primary, 0.12))
            })
        })
        .focus_visible(|look| look.z(10))
        .when_data("aria-pressed", |look| {
            look.bg(mix(black(), theme().primary, 0.12))
        })
}

fn count_segment_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .px_1()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.14)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(1.0), white().opacity(0.12)).inset(),
        ])
        .ring(theme().hairline, mix(black(), theme().primary, 0.18))
        .dark(|look| look.ring_color(mix(white(), theme().primary, 0.15)))
}

type Vote = i32;

fn next_vote_of(current_vote: Vote, cast_vote: Vote) -> Vote {
    if current_vote == cast_vote {
        return 0;
    }
    cast_vote
}

pub struct Button28 {
    key: Key,
}

component!(Button28);
ndekoui_gpui::default_new!(Button28);

#[allow(dead_code)]
impl Button28 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button28 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let vote: Signal<Vote> = use_signal(window, cx, || 0);
        let score = BASE_SCORE + vote();
        let is_upvoted = vote() == 1;
        let is_downvoted = vote() == -1;
        let score_value = f64::from(score);
        let cast_vote = move |cast: Vote| {
            let next_vote = next_vote_of(vote(), cast);
            vote.set(next_vote);
        };
        let upvote = {
            let cast_vote = cast_vote.clone();
            move |_| cast_vote(1)
        };
        let downvote = move |_| cast_vote(-1);
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_px())),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .size(ButtonSize::Icon)
                    .aria_label("Upvote")
                    .aria_pressed(is_upvoted)
                    .on_click(upvote)
                    .child(ChevronUpIcon::new()),
            )
            .child(
                div()
                    .look(count_segment_look())
                    .child(
                        div()
                            .look(Look::new().flex())
                            .data("aria-hidden", true)
                            .child(MotionNumber::new().value(score_value)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("Score {score}")),
                    ),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .size(ButtonSize::Icon)
                    .aria_label("Downvote")
                    .aria_pressed(is_downvoted)
                    .on_click(downvote)
                    .child(ChevronDownIcon::new()),
            )
    }
}
