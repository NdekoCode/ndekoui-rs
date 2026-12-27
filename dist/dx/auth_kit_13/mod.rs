use dioxus::prelude::*;

use crate::components::auth_kit_13::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit_13::parts::done_step::DoneStep;
use crate::components::auth_kit_13::parts::preview_note::PreviewNote;
use crate::components::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::copy_button::CopyButton;
use crate::components::qr_code::QrCode;

const PREVIEW_CODE: &str = "135790";

const SETUP_KEY: &str = "K7QXM2VD5TRB4HWC";

const SETUP_KEY_LABEL: &str = "K7QX M2VD 5TRB 4HWC";

const SETUP_URI: &str =
    "otpauth://totp/Halden:zola.mbeki@halden.example?secret=K7QXM2VD5TRB4HWC&issuer=Halden";

const STEP_NUMBER: &str = "bg-foreground/[0.06] flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-medium tabular-nums";

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "set-up"
}

#[component]
fn SetupStep(number: usize, #[props(into)] title: String, children: Element) -> Element {
    rsx! {
        li { class: "flex gap-3",
            span { "aria-hidden": "true", class: STEP_NUMBER, "{number}" }
            div { class: "flex min-w-0 flex-1 flex-col gap-3 pt-0.5",
                h3 { class: "text-[13px] font-medium text-pretty", "{title}" }
                {children}
            }
        }
    }
}

#[component]
pub fn AuthKit13() -> Element {
    let mut is_done = use_signal(|| false);
    let check = use_code_check(PREVIEW_CODE, move || is_done.set(true));
    let submit = move |event: FormEvent| {
        event.prevent_default();
        check.submit();
    };
    let start_over = move |_: ()| {
        check.reset();
        is_done.set(false);
    };

    let shown_step = match is_done() {
        true => rsx! {
            DoneStep {
                title: "Two-factor sign in is on",
                action: "Set up again",
                on_action: start_over,
                "From now on we ask for a code from your app after your password."
            }
        },
        false => rsx! {
            AuthHead {
                title: "Add an authenticator app",
                "It shows a new code every thirty seconds, even offline."
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-6",
                ol { class: "flex flex-col gap-6",
                    SetupStep { number: 1, title: "Scan this code with your authenticator app",
                        div { class: "flex flex-col gap-4 sm:flex-row sm:items-center",
                            QrCode {
                                value: SETUP_URI,
                                label: "QR code that adds Halden to your authenticator app",
                                class: "hairline-ring ring-border size-44 self-center",
                            }
                            div { class: "flex min-w-0 flex-1 flex-col gap-2",
                                p { class: "text-muted-foreground text-xs text-pretty",
                                    "No camera at hand? Type this key in the app instead."
                                }
                                div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-1.5 pl-3",
                                    code { class: "min-w-0 flex-1 font-mono text-xs break-words", "{SETUP_KEY_LABEL}" }
                                    CopyButton { text: SETUP_KEY, label: "Copy the setup key" }
                                }
                            }
                        }
                    }
                    SetupStep { number: 2, title: "Type the code the app shows now",
                        div { class: "max-w-80",
                            CodeCheckField { check, label: "Six digit code" }
                        }
                    }
                }
                SubmitButton {
                    label: "Turn on two-factor sign in",
                    working_label: "Checking the code",
                    is_working: check.is_checking(),
                }
            }
            PreviewNote { text: "The setup key is made up. The code this preview accepts is", secret: PREVIEW_CODE }
        },
    };

    rsx! {
        AuthCard { class: "max-w-lg",
            StepSwap { step_key: key_of(is_done()), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
