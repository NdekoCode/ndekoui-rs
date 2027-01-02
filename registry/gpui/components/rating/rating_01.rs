use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::rating::{Rating, RatingSize, rating_text_of};
use crate::components::ui::textarea::Textarea;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const PARTS: [&str; 4] = ["Comfort", "Cleanliness", "Welcome", "Location"];

fn average_of(scores: &[f64]) -> f64 {
    let given: Vec<f64> = scores
        .iter()
        .copied()
        .filter(|score| *score > 0.0)
        .collect();
    if given.is_empty() {
        return 0.0;
    }
    let total: f64 = given.iter().sum();
    total / given.len() as f64
}

fn left_text_of(scores: &[f64]) -> String {
    let left = scores.iter().filter(|score| **score == 0.0).count();
    match left {
        0 => "Ready to send.".to_string(),
        1 => "1 part left to rate.".to_string(),
        _ => format!("{left} parts left to rate."),
    }
}

fn is_complete(scores: &[f64]) -> bool {
    scores.iter().all(|score| *score > 0.0)
}

fn average_text_of(average: f64) -> String {
    if average == 0.0 {
        return "No score yet".to_string();
    }
    format!("{average:.1} on average")
}

pub struct Rating01 {
    key: Key,
}

component!(Rating01);
ndekoui_gpui::default_new!(Rating01);

#[allow(dead_code)]
impl Rating01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Rating01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scores = use_signal(window, cx, || vec![0.0; PARTS.len()]);
        let comment = use_signal(window, cx, String::new);
        let is_sent = use_signal(window, cx, || false);
        let average = average_of(&scores.read());
        let can_send = is_complete(&scores.read());
        let left_text = left_text_of(&scores.read());
        let sent_comment = comment.read().trim().to_string();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Your stay")
            .child(
                AnimatedSize::new()
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3().pb_4())
                            .child(
                                MeshTile::new()
                                    .look(
                                        Look::new()
                                            .size_12()
                                            .flex_shrink_0()
                                            .rounded(theme().radius_lg),
                                    )
                                    .seed("Copper Attic"),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Copper Attic, two nights"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(average_text_of(average)),
                                    ),
                            ),
                    )
                    .map(|parent| {
                        if is_sent() {
                            return parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap_3()
                                                .py_2()
                                                .text_center(),
                                        )
                                        .child(
                                            DrawnCheck::new()
                                                .look(Look::new().size_9())
                                                .tone(DrawnCheckTone::Success),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Your review is with the host"),
                                        )
                                        .child(
                                            Rating::new()
                                                .label("Your average")
                                                .value(average)
                                                .read_only(true),
                                        )
                                        .when(
                                            !sent_comment.is_empty(),
                                            |parent| {
                                                parent
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(sent_comment),
                                                    )
                                            },
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| is_sent.set(false))
                                                .child("Change my review"),
                                        ),
                                );
                        }
                        parent
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .role(Role::List)
                                            .children(
                                                PARTS
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(index, part)| {
                                                        div()
                                                            .id(part)
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .h_9()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .gap_3(),
                                                            )
                                                            .child(
                                                                div().look(Look::new().text_size(px(13.0))).child(part),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().items_center().gap_2())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0))
                                                                                    .tabular(),
                                                                            )
                                                                            .child(rating_text_of(scores.read()[index], 5)),
                                                                    )
                                                                    .child(
                                                                        Rating::new()
                                                                            .label(part)
                                                                            .size(RatingSize::Default)
                                                                            .value(scores.read()[index])
                                                                            .on_value_change({
                                                                                let scores = scores.clone();
                                                                                move |next: f64| scores.write()[index] = next
                                                                            }),
                                                                    ),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .child(
                                        Textarea::new()
                                            .look(Look::new().min_h_20())
                                            .aria_label("Comment for the host")
                                            .placeholder("Anything the host should know")
                                            .value(comment())
                                            .on_value_change(move |next: String| comment.set(next)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().items_center().justify_between().gap_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(left_text),
                                            )
                                            .child(
                                                Button::new()
                                                    .disabled(!can_send)
                                                    .on_click(move |_| is_sent.set(true))
                                                    .child("Send the review"),
                                            ),
                                    ),
                            )
                    }),
            )
    }
}
