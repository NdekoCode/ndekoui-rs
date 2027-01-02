use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w_96()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const CODE_LENGTH: usize = 6;

const EXPECTED: &str = "246810";

const SEND_MS: u64 = 900;

const TICK_MS: u64 = 1000;

const WAIT_SECONDS: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Number,
    Sending,
    Code,
    Done,
}

fn send_label_of(is_sending: bool) -> &'static str {
    if is_sending {
        return "Sending the code";
    }
    "Text me a code"
}

fn resend_label_of(left: u32) -> String {
    match left {
        0 => "Send a new code".to_string(),
        1 => "New code in 1 second".to_string(),
        _ => format!("New code in {left} seconds"),
    }
}

fn number_error_of(phone: &PhoneNumber, was_left: bool) -> Option<&'static str> {
    let is_short = !phone.is_empty() && !phone.is_complete();
    if was_left && is_short {
        return Some("This number looks too short.");
    }
    None
}

pub struct PhoneInput01 {
    key: Key,
}

component!(PhoneInput01);
ndekoui_gpui::default_new!(PhoneInput01);

#[allow(dead_code)]
impl PhoneInput01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PhoneInput01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phone = use_signal(window, cx, || PhoneNumber::new("GB", ""));
        let was_left = use_signal(window, cx, || false);
        let step = use_signal(window, cx, || Step::Number);
        let code = use_signal(window, cx, String::new);
        let is_wrong = use_signal(window, cx, || false);
        let left = use_signal(window, cx, || 0_u32);
        use_cleanup_effect(window, cx, {
            let left = left.clone();
            let step = step.clone();
            move || {
                if step() != Step::Sending {
                    return;
                }
                let timer = start_timeout(
                    {
                        let left = left.clone();
                        let step = step.clone();
                        move || {
                            left.set(WAIT_SECONDS);
                            step.set(Step::Code);
                        }
                    },
                    SEND_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let left = left.clone();
            move || {
                let seconds = left();
                if seconds == 0 {
                    return;
                }
                let timer = start_timeout(
                    {
                        let left = left.clone();
                        move || left.set(seconds - 1)
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let send = {
            let phone = phone.clone();
            let step = step.clone();
            let was_left = was_left.clone();
            move |_: FormEvent| {
                prevent_default();
                was_left.set(true);
                if phone.read().is_complete() {
                    step.set(Step::Sending);
                }
            }
        };
        let check = {
            let is_wrong = is_wrong.clone();
            let step = step.clone();
            move |entered: String| {
                if entered == EXPECTED {
                    step.set(Step::Done);
                    return;
                }
                is_wrong.set(true);
            }
        };
        let restart = {
            let code = code.clone();
            let is_wrong = is_wrong.clone();
            let step = step.clone();
            move |_: ClickEvent| {
                code.set(String::new());
                is_wrong.set(false);
                step.set(Step::Number);
            }
        };
        let is_sending = step() == Step::Sending;
        let shown_number = phone.read().international();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Confirm your number")
            .child(
                AnimatedSize::new()
                    .child(
                        match step() {
                            Step::Number | Step::Sending => {
                                control::form(
                                        send,
                                        div()
                                            .look(Look::new().flex().flex_col().gap_4())
                                            .child(
                                                div()
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_sm()
                                                                    .line_height(rems(1.25))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child("Add your phone number"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .mt_1()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(
                                                                "The courier calls it only when nobody opens the door.",
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                PhoneInput::new()
                                                    .label("Phone number")
                                                    .value(phone())
                                                    .error(
                                                        number_error_of(&phone.read(), was_left())
                                                            .map(str::to_string),
                                                    )
                                                    .disabled(is_sending)
                                                    .on_value_change({
                                                        let phone = phone.clone();
                                                        let was_left = was_left.clone();
                                                        move |next: PhoneNumber| {
                                                            was_left.set(false);
                                                            phone.set(next);
                                                        }
                                                    })
                                                    .on_blur(move |_| was_left.set(true)),
                                            )
                                            .child(
                                                Button::new()
                                                    .r#type("submit")
                                                    .size(ButtonSize::Lg)
                                                    .disabled(is_sending || phone.read().is_empty())
                                                    .child(send_label_of(is_sending)),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            Step::Code => {
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        div()
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Enter the code"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .mt_1()
                                                            .text_size(px(13.0))
                                                            .tabular(),
                                                    )
                                                    .child(
                                                        format!(
                                                            "Sent to {shown_number}. In this demo the code is {EXPECTED}."
                                                        ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        OtpField::new()
                                            .length(CODE_LENGTH)
                                            .aria_label("Code")
                                            .value(code())
                                            .on_value_change({
                                                let code = code.clone();
                                                let is_wrong = is_wrong.clone();
                                                move |next: String| {
                                                    is_wrong.set(false);
                                                    code.set(next);
                                                }
                                            })
                                            .on_value_complete(check)
                                            .children(
                                                (0..CODE_LENGTH)
                                                    .map(|position| {
                                                        OtpFieldInput::new()
                                                            .key(position)
                                                            .aria_label(format!("Digit {}", position + 1))
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().destructive_ink)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .empty(|look| look.hidden()),
                                            )
                                            .role(Role::Alert)
                                            .when(
                                                is_wrong(),
                                                |parent| parent.child("This is not the code we sent."),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_wrap().gap_2())
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Outline)
                                                    .disabled(left() > 0)
                                                    .on_click({
                                                        let left = left.clone();
                                                        move |_| {
                                                            code.set(String::new());
                                                            left.set(WAIT_SECONDS);
                                                        }
                                                    })
                                                    .child(resend_label_of(left())),
                                            )
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Ghost)
                                                    .on_click(restart)
                                                    .child("Change the number"),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            Step::Done => {
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_3()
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
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(format!("{shown_number} is confirmed")),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click(restart)
                                            .child("Use another number"),
                                    )
                                    .into_any_element()
                            }
                        },
                    ),
            )
    }
}
