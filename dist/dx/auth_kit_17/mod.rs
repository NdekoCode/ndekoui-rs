use dioxus::prelude::*;
use ndekoui_dioxus::icons::MonitorIcon;

use crate::components::auth_kit_17::parts::done_step::DoneStep;
use crate::components::auth_kit_17::parts::step_action::StepAction;
use crate::components::auth_kit_17::parts::timing::use_after;
use crate::components::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::button::{Button, ButtonSize};
use crate::components::field::{Field, FieldLabel};
use crate::components::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator, OtpValidation};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};

const CHECK_MS: u64 = 1000;

const CODE_LENGTH: usize = 8;

const SEPARATOR_AFTER: usize = 3;

const DEVICE_CODE: &str = "HLDN7K4P";

const DEVICE_CODE_LABEL: &str = "HLDN-7K4P";

const SCREEN: &str = "bg-foreground text-background flex flex-col items-center gap-1 rounded-lg px-4 py-5 text-center";

const DETAILS: [(&str, &str); 3] = [
    ("Device", "Living room TV"),
    ("Place", "Goma, DR Congo"),
    ("Asks for", "Watching your shared boards"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Code,
    Confirm,
    Allowed,
    Refused,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Code => "code",
        Step::Confirm => "confirm",
        Step::Allowed => "allowed",
        Step::Refused => "refused",
    }
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Character {position} of {CODE_LENGTH}")
}

fn code_problem_of(code: &str) -> Option<String> {
    if code.len() < CODE_LENGTH {
        return Some("Enter the eight characters on the screen".to_string());
    }
    if code != DEVICE_CODE {
        return Some("No device is waiting with this code".to_string());
    }
    None
}

#[component]
pub fn AuthKit17() -> Element {
    let mut step = use_signal(|| Step::Code);
    let mut code = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut is_checking = use_signal(|| false);
    let finish = move || {
        is_checking.set(false);
        let problem = code_problem_of(&code.peek());
        let is_right = problem.is_none();
        error.set(problem);
        if is_right {
            step.set(Step::Confirm);
        }
    };
    use_after(move || *is_checking.read(), CHECK_MS, finish);

    let change_code = move |text: String| {
        code.set(text);
        error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let is_short = code.peek().len() < CODE_LENGTH;
        if is_short {
            error.set(code_problem_of(&code.peek()));
            return;
        }
        is_checking.set(true);
    };
    let start_over = move |_: ()| {
        code.set(String::new());
        error.set(None);
        step.set(Step::Code);
    };
    let uppercase = use_callback(move |text: String| text.to_ascii_uppercase());

    let current = step();
    let shown_step = match current {
        Step::Code => rsx! {
            AuthHead {
                mark: rsx! {
                    AuthMark {
                        MonitorIcon {}
                    }
                },
                title: "Connect a device",
                "Type the code it shows. You will not need your password on it."
            }
            div { class: SCREEN,
                span { class: "text-xs opacity-70", "On the TV in this preview" }
                span { class: "font-mono text-xl font-medium", "{DEVICE_CODE_LABEL}" }
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-4",
                Field { invalid: error.read().is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Code on the screen" }
                    OtpField {
                        length: CODE_LENGTH,
                        value: code(),
                        validation_type: OtpValidation::Alphanumeric,
                        normalize_value: uppercase,
                        autocomplete: "off",
                        read_only: is_checking(),
                        on_value_change: change_code,
                        on_value_complete: move |_: String| is_checking.set(true),
                        class: "justify-between gap-1",
                        for index in 0..CODE_LENGTH {
                            OtpFieldInput {
                                key: "{index}",
                                aria_label: slot_label_of(index),
                                class: "size-7.5 sm:size-9",
                            }
                            if index == SEPARATOR_AFTER {
                                OtpFieldSeparator {}
                            }
                        }
                    }
                    ErrorPresence { error: error() }
                }
                SubmitButton {
                    label: "Find the device",
                    working_label: "Looking for it",
                    is_working: is_checking(),
                }
            }
        },
        Step::Confirm => rsx! {
            AuthHead {
                title: "Is this your device",
                "Allow it only if you are looking at it right now."
            }
            dl { class: "hairline-ring ring-border divide-border divide-y rounded-lg text-[13px]",
                for (term , detail) in DETAILS {
                    div {
                        key: "{term}",
                        class: "flex items-start justify-between gap-4 px-3 py-2.5",
                        dt { class: "text-muted-foreground shrink-0", "{term}" }
                        dd { class: "min-w-0 text-end font-medium text-pretty", "{detail}" }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| step.set(Step::Allowed),
                    "Allow this device"
                }
                StepAction { on_action: move |_| step.set(Step::Refused), "It is not mine" }
            }
        },
        Step::Allowed => rsx! {
            DoneStep {
                title: "Look at your TV",
                action: "Connect another device",
                on_action: start_over,
                "It is signed in. You can disconnect it from your account at any time."
            }
        },
        Step::Refused => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        StatusOrb { tone: StatusOrbTone::Error }
                    },
                    title: "Device refused",
                    "The code no longer works. If somebody sent it to you, they wanted access to your account."
                }
            }
            StepAction { on_action: start_over, "Enter another code" }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
