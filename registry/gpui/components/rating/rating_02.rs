use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::rating::{Rating, RatingSize};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w_96()
        .flex_col()
        .items_center()
        .rounded(theme().radius_xl)
        .p_5()
        .text_center()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn reason_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .h_8()
        .cursor_pointer()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn reason_on_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .ring_color(theme().primary.opacity(0.4))
}

const LOW_REASONS: [&str; 4] = ["Late", "Cold food", "Wrong door", "Item missing"];

const HIGH_REASONS: [&str; 4] = ["On time", "Careful", "Friendly", "Followed the note"];

const LOW_LIMIT: f64 = 3.0;

fn question_of(score: f64) -> &'static str {
    if score == 0.0 {
        return "How was the delivery?";
    }
    if score <= LOW_LIMIT {
        return "What should have gone better?";
    }
    "What did Kofi do well?"
}

fn reasons_of(score: f64) -> [&'static str; 4] {
    if score <= LOW_LIMIT {
        return LOW_REASONS;
    }
    HIGH_REASONS
}

fn toggled(mut picked: Vec<&'static str>, reason: &'static str) -> Vec<&'static str> {
    if picked.contains(&reason) {
        picked.retain(|listed| *listed != reason);
        return picked;
    }
    picked.push(reason);
    picked
}

fn message_of(is_sent: bool, score: f64) -> &'static str {
    if !is_sent {
        return "";
    }
    if score <= LOW_LIMIT {
        return "Sorry about that. The kitchen sees this today.";
    }
    "Thank you. Kofi will see it after the shift."
}

fn tone_of(is_on: bool) -> Look {
    if is_on {
        return reason_on_look();
    }
    Look::new()
}

pub struct Rating02 {
    key: Key,
}

component!(Rating02);
ndekoui_gpui::default_new!(Rating02);

#[allow(dead_code)]
impl Rating02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Rating02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let score = use_signal(window, cx, || 0.0_f64);
        let picked = use_signal(window, cx, Vec::<&'static str>::new);
        let is_sent = use_signal(window, cx, || false);
        let has_score = score() > 0.0;
        let message = message_of(is_sent(), score());
        let rate = {
            let picked = picked.clone();
            let score = score.clone();
            move |next: f64| {
                let was_low = score() <= LOW_LIMIT;
                let is_low = next <= LOW_LIMIT;
                if was_low != is_low {
                    picked.set(Vec::new());
                }
                score.set(next);
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Rate the delivery")
            .child(
                Avatar::new()
                    .look(Look::new().size(rems(3.5)))
                    .seed("Kofi Barend"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Kofi Barend, order 2291"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_3()
                            .mb_3()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM)
                            .balance(),
                    )
                    .child(question_of(score())),
            )
            .child(
                Rating::new()
                    .label("Delivery")
                    .size(RatingSize::Lg)
                    .value(score())
                    .disabled(is_sent())
                    .on_value_change(move |next: f64| rate(next)),
            )
            .child(
                AnimatedSize::new()
                    .look(Look::new().w_full())
                    .map(|parent| {
                        if is_sent() {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_3()
                                            .pt_4()
                                            .transition(Moves::OPACITY, 200, Curve::Default)
                                            .starting(|look| look.opacity(0.0)),
                                    )
                                    .child(
                                        div().look(Look::new().text_size(px(13.0))).child(message),
                                    )
                                    .child(
                                        Button::new()
                                            .on_click(move |_| is_sent.set(false))
                                            .child("Change my answer"),
                                    ),
                            );
                        }
                        if has_score {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_4()
                                            .pt_4()
                                            .transition(Moves::OPACITY, 200, Curve::Default)
                                            .starting(|look| look.opacity(0.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .justify_center()
                                                    .gap_2(),
                                            )
                                            .role(Role::Group)
                                            .aria_label("Reasons")
                                            .children(reasons_of(score()).into_iter().map(
                                                |reason| {
                                                    html::button()
                                                        .key(reason)
                                                        .look(cn([
                                                            reason_look(),
                                                            tone_of(
                                                                picked.read().contains(&reason),
                                                            ),
                                                        ]))
                                                        .aria_pressed(
                                                            picked.read().contains(&reason),
                                                        )
                                                        .on_click({
                                                            let picked = picked.clone();
                                                            let reason = reason;
                                                            move |_| {
                                                                let next = toggled(
                                                                    picked.cloned(),
                                                                    reason,
                                                                );
                                                                picked.set(next);
                                                            }
                                                        })
                                                        .child(reason)
                                                },
                                            )),
                                    )
                                    .child(
                                        Button::new()
                                            .on_click(move |_| is_sent.set(true))
                                            .child("Send my rating"),
                                    ),
                            );
                        }
                        parent
                    }),
            )
            .child(LiveRegion::new().message(message))
    }
}
