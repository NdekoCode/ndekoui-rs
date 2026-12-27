use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EyeIcon, EyeOffIcon, FingerprintIcon, KeyIcon, ShieldCheckIcon};

use crate::components::auth_kit_22::parts::password_field::PasswordField;
use crate::components::auth_kit_22::parts::preview_note::PreviewNote;
use crate::components::auth_kit_22::parts::step_action::StepAction;
use crate::components::auth_kit_22::parts::timing::use_after;
use crate::components::auth_card::{AuthDivider, SubmitButton, clock_of, use_countdown};
use crate::components::button::{Button, ButtonVariant};
use crate::components::chat_motion::{Fold, Swap};
use crate::components::copy_button::CopyButton;
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

const WORK_MS: u64 = 900;

const TRUST_SECONDS: u32 = 120;

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const ACCESS_KEY: &str = "hld_key_7Qm2Xv9Rt4Wb8Nz3";

const HIDDEN_KEY: &str = "hld_key_················";

const PANEL: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-xl overflow-hidden rounded-xl text-[13px]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Proof {
    Password,
    Passkey,
}

fn proof_problem_of(proof: Proof, password: &str) -> Option<String> {
    if proof == Proof::Passkey {
        return None;
    }
    if password == PREVIEW_PASSWORD {
        return None;
    }
    Some("That password is not right".to_string())
}

fn shown_key_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return ACCESS_KEY;
    }
    HIDDEN_KEY
}

fn action_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide";
    }
    "Reveal"
}

fn action_glyph_of(is_revealed: bool) -> Element {
    if is_revealed {
        return rsx! {
            EyeOffIcon {}
        };
    }
    rsx! {
        EyeIcon {}
    }
}

#[component]
pub fn AuthKit22() -> Element {
    let mut is_open = use_signal(|| false);
    let mut wants_key = use_signal(|| false);
    let mut proof = use_signal(|| None::<Proof>);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut seconds = use_countdown();

    let check = move || {
        let Some(given) = *proof.peek() else {
            return;
        };
        proof.set(None);
        let problem = proof_problem_of(given, &password.peek());
        let is_confirmed = problem.is_none();
        error.set(problem);
        if is_confirmed {
            seconds.set(TRUST_SECONDS);
            wants_key.set(true);
            is_open.set(false);
        }
    };
    use_after(move || proof.read().is_some(), WORK_MS, check);

    let toggle_key = move |_: MouseEvent| {
        let is_trusted = *seconds.peek() > 0;
        if is_trusted {
            wants_key.toggle();
            return;
        }
        password.set(String::new());
        error.set(None);
        is_open.set(true);
    };
    let change_open = move |next: bool| {
        if !next {
            proof.set(None);
        }
        is_open.set(next);
    };
    let change_password = move |text: String| {
        password.set(text);
        error.set(None);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if password.peek().is_empty() {
            error.set(Some("Enter your password".to_string()));
            return;
        }
        proof.set(Some(Proof::Password));
    };
    let use_passkey = move |_: ()| proof.set(Some(Proof::Passkey));

    let is_trusted = seconds() > 0;
    let is_revealed = is_trusted && wants_key();
    let is_checking = proof.read().is_some();
    let clock = clock_of(seconds());
    rsx! {
        section { class: PANEL,
            header { class: "border-border flex flex-col gap-0.5 border-b px-4 py-3 sm:px-5",
                h2 { class: "text-sm font-semibold", "Access key" }
                p { class: "text-muted-foreground text-pretty",
                    "Anyone who has it can read your workspace."
                }
            }
            div { class: "flex flex-wrap items-center gap-3 px-4 py-4 sm:px-5",
                KeyIcon { class: "text-muted-foreground size-4 shrink-0" }
                code { class: "min-w-0 flex-1 basis-48 font-mono text-xs break-all", "{shown_key_of(is_revealed)}" }
                if is_revealed {
                    CopyButton { text: ACCESS_KEY, label: "Copy the access key" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: toggle_key,
                    Swap { swap_key: is_revealed.to_string(), {action_glyph_of(is_revealed)} }
                    "{action_label_of(is_revealed)}"
                }
            }
            Fold { open: is_trusted,
                p { class: "bg-foreground/[0.025] text-muted-foreground flex items-center gap-2 px-4 py-3 text-xs sm:px-5",
                    ShieldCheckIcon { class: "text-success-foreground size-4 shrink-0" }
                    span {
                        "You confirmed it is you. We ask again in "
                        span { class: "text-foreground tabular-nums", "{clock}" }
                    }
                }
            }
            Dialog { open: is_open(), on_open_change: change_open,
                DialogContent { class: "max-w-sm",
                    DialogHeader {
                        DialogTitle { "Confirm it is you" }
                        DialogDescription { "The access key opens your workspace, so we check before showing it." }
                    }
                    div { class: "flex flex-col gap-4",
                        form {
                            novalidate: true,
                            onsubmit: submit,
                            class: "flex flex-col gap-4",
                            PasswordField {
                                label: "Password",
                                value: password(),
                                error: error(),
                                autocomplete: "current-password",
                                read_only: is_checking,
                                on_value_change: change_password,
                            }
                            SubmitButton {
                                label: "Confirm and reveal",
                                working_label: "Checking",
                                is_working: is_checking,
                            }
                        }
                        AuthDivider { label: "or" }
                        StepAction { disabled: is_checking, on_action: use_passkey,
                            FingerprintIcon {}
                            "Use a passkey"
                        }
                        PreviewNote { text: "The password this preview accepts is", secret: PREVIEW_PASSWORD }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
