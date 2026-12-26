use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

#[component]
pub fn PhoneInput01() -> Element {
    let mut phone = use_signal(|| PhoneNumber::new("GB", ""));
    let mut was_left = use_signal(|| false);
    let mut step = use_signal(|| Step::Number);
    let mut code = use_signal(String::new);
    let mut is_wrong = use_signal(|| false);
    let mut left = use_signal(|| 0_u32);
    use_cleanup_effect(move || {
        if step() != Step::Sending {
            return;
        }
        let timer = start_timeout(
            move || {
                left.set(WAIT_SECONDS);
                step.set(Step::Code);
            },
            SEND_MS,
        );
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        let seconds = left();
        if seconds == 0 {
            return;
        }
        let timer = start_timeout(move || left.set(seconds - 1), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let send = move |event: FormEvent| {
        event.prevent_default();
        was_left.set(true);
        if phone.read().is_complete() {
            step.set(Step::Sending);
        }
    };
    let check = move |entered: String| {
        if entered == EXPECTED {
            step.set(Step::Done);
            return;
        }
        is_wrong.set(true);
    };
    let restart = move |_: MouseEvent| {
        code.set(String::new());
        is_wrong.set(false);
        step.set(Step::Number);
    };
    let is_sending = step() == Step::Sending;
    let shown_number = phone.read().international();
    rsx! {
        section { aria_label: "Confirm your number", class: CARD,
            AnimatedSize {
                match step() {
                    Step::Number | Step::Sending => rsx! {
                        form { class: "flex flex-col gap-4", novalidate: true, onsubmit: send,
                            div {
                                h3 { class: "text-sm font-medium", "Add your phone number" }
                                p { class: "text-muted-foreground mt-1 text-[13px] text-pretty",
                                    "The courier calls it only when nobody opens the door."
                                }
                            }
                            PhoneInput {
                                label: "Phone number",
                                value: phone(),
                                error: number_error_of(&phone.read(), was_left()).map(str::to_string),
                                disabled: is_sending,
                                on_value_change: move |next: PhoneNumber| {
                                    was_left.set(false);
                                    phone.set(next);
                                },
                                onblur: move |_| was_left.set(true),
                            }
                            Button {
                                r#type: "submit",
                                size: ButtonSize::Lg,
                                disabled: is_sending || phone.read().is_empty(),
                                "{send_label_of(is_sending)}"
                            }
                        }
                    },
                    Step::Code => rsx! {
                        div { class: "flex flex-col gap-4",
                            div {
                                h3 { class: "text-sm font-medium", "Enter the code" }
                                p { class: "text-muted-foreground mt-1 text-[13px] text-pretty tabular-nums",
                                    "Sent to {shown_number}. In this demo the code is {EXPECTED}."
                                }
                            }
                            OtpField {
                                length: CODE_LENGTH,
                                aria_label: "Code",
                                value: code(),
                                on_value_change: move |next: String| {
                                    is_wrong.set(false);
                                    code.set(next);
                                },
                                on_value_complete: check,
                                for position in 0..CODE_LENGTH {
                                    OtpFieldInput { key: "{position}", aria_label: "Digit {position + 1}" }
                                }
                            }
                            p { role: "alert", class: "text-destructive-ink text-xs empty:hidden",
                                if is_wrong() {
                                    "This is not the code we sent."
                                }
                            }
                            div { class: "flex flex-wrap gap-2",
                                Button {
                                    variant: ButtonVariant::Outline,
                                    disabled: left() > 0,
                                    onclick: move |_| {
                                        code.set(String::new());
                                        left.set(WAIT_SECONDS);
                                    },
                                    "{resend_label_of(left())}"
                                }
                                Button { variant: ButtonVariant::Ghost, onclick: restart, "Change the number" }
                            }
                        }
                    },
                    Step::Done => rsx! {
                        div { class: "flex flex-col items-center gap-3 text-center",
                            DrawnCheck { tone: DrawnCheckTone::Success, class: "size-9" }
                            h3 { class: "text-sm font-medium tabular-nums", "{shown_number} is confirmed" }
                            Button { variant: ButtonVariant::Outline, onclick: restart, "Use another number" }
                        }
                    },
                }
            }
        }
    }
}
