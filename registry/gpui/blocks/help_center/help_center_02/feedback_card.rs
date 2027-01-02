use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ThumbsDownIcon, ThumbsUpIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};
use crate::components::ui::textarea::Textarea;

use super::session::{Answer, FeedbackState, FeedbackStatus};

const REASON_LIMIT: usize = 280;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn no_button_look() -> Look {
    Look::new().when_data("aria-pressed", |look| {
        look.bg(theme().foreground.opacity(0.06))
    })
}

fn thanks_title_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
}

fn change_link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .mt_1()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn thanks_line_of(has_note: bool) -> &'static str {
    if has_note {
        return "Your note goes to the team that writes these articles, and someone reads every one.";
    }
    "Your answer helps us decide which articles to rewrite first."
}

pub struct FeedbackCard {
    key: Key,
    state: FeedbackState,
    pressed: Option<&'static str>,
    on_answer: EventHandler<Answer>,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
    on_skip: EventHandler<()>,
    on_change: EventHandler<()>,
}

component!(FeedbackCard);

#[allow(dead_code)]
impl FeedbackCard {
    #[track_caller]
    pub fn new(state: FeedbackState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_answer: Callback::new(|_| {}),
            on_type: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_skip: Callback::new(|_| {}),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_answer(mut self, on_answer: impl Fn(Answer) + 'static) -> Self {
        self.on_answer = Callback::new(on_answer);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_skip(mut self, on_skip: impl Fn(()) + 'static) -> Self {
        self.on_skip = Callback::new(on_skip);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(()) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for FeedbackCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_answer,
            on_type,
            on_send,
            on_skip,
            on_change,
            ..
        } = self;

        let question_id = use_id(window, cx);
        let reason_id = use_id(window, cx);
        let is_thanked = state.status == FeedbackStatus::Thanked;
        let is_explaining = state.status == FeedbackStatus::Explaining;
        let reason = state.reason.trim();
        let can_send = !reason.is_empty();
        let is_yes_pressed = pressed == Some("answer-yes");
        let is_no_pressed = pressed == Some("answer-no");
        let is_send_pressed = pressed == Some("send");
        let yes_look = pressed_quiet_of(is_yes_pressed);
        let no_look = pressed_quiet_of(is_no_pressed);
        let no_look = cn([no_button_look(), no_look]);
        let send_look = pressed_solid_of(is_send_pressed);
        let thanks_look = cn([thanks_title_look(), focus_ring()]);
        let change_look = cn([change_link_look(), focus_ring()]);
        let thanks_line = thanks_line_of(state.has_note);
        let send = {
            let can_send = can_send.clone();
            move |_: FormEvent| {
                prevent_default();
                if can_send {
                    on_send.call(());
                }
            }
        };
        div().look(card_look()).child(
            AnimatedSize::new()
                .when(!is_thanked, |parent| {
                    parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex_1()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Was this article helpful?"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(
                                                Button::new()
                                                    .look(yes_look)
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Sm)
                                                    .on_click({
                                                        let on_answer = on_answer.clone();
                                                        move |_| on_answer.call(Answer::Yes)
                                                    })
                                                    .data("answer-yes", true)
                                                    .child(
                                                        ThumbsUpIcon::new()
                                                            .look(Look::new().size_3p5()),
                                                    )
                                                    .child("Yes"),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(no_look)
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(move |_| on_answer.call(Answer::No))
                                                    .aria_pressed(is_explaining)
                                                    .child(
                                                        ThumbsDownIcon::new()
                                                            .look(Look::new().size_3p5()),
                                                    )
                                                    .child("No"),
                                            ),
                                    ),
                            )
                            .child(
                                Fold::new().open(is_explaining).child(control::form(
                                    send,
                                    div()
                                        .look(Look::new().flex().flex_col().gap_2().pb_0p5())
                                        .child(
                                            html::label()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .r#for(reason_id.clone())
                                                .child("What was missing or wrong?"),
                                        )
                                        .child(
                                            Textarea::new()
                                                .id(reason_id.clone())
                                                .data("reason", true)
                                                .rows(2)
                                                .maxlength(REASON_LIMIT)
                                                .placeholder("A sentence is enough")
                                                .value(state.reason.clone())
                                                .on_value_change(move |text: String| {
                                                    on_type.call(text)
                                                }),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_2())
                                                .child(
                                                    Button::new()
                                                        .look(send_look)
                                                        .r#type("submit")
                                                        .size(ButtonSize::Sm)
                                                        .disabled(!can_send)
                                                        .child("Send"),
                                                )
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_| on_skip.call(()))
                                                        .child("Skip"),
                                                ),
                                        ),
                                )),
                            ),
                    )
                })
                .when(is_thanked, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_start()
                                    .gap_3()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                StatusOrb::new()
                                    .tone(StatusOrbTone::Success)
                                    .size(StatusOrbSize::Sm),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .items_start()
                                            .gap_1(),
                                    )
                                    .child(
                                        html::tag()
                                            .look(thanks_look)
                                            .id(question_id.clone())
                                            .data("thanks", true)
                                            .tabindex(-1)
                                            .child("Thanks for telling us"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(thanks_line),
                                    )
                                    .child(
                                        html::button()
                                            .look(change_look)
                                            .on_click(move |_| on_change.call(()))
                                            .child("Change my answer"),
                                    ),
                            ),
                    )
                }),
        )
    }
}
