use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FaceIdIcon, LoaderCircleIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

use super::data::{PRODUCT_NAME, PROMPT_MS, Step};
use super::parts::use_delay;
use super::session::Session;

fn title_of(is_signing_in: bool) -> String {
    if is_signing_in {
        return format!("Sign in to {PRODUCT_NAME}?");
    }
    format!("Save a passkey for {PRODUCT_NAME}?")
}

fn line_of(is_checking: bool) -> &'static str {
    if is_checking {
        return "Checking that it is you";
    }
    "Your device asks for your face, fingerprint or screen lock."
}

#[component]
pub fn DevicePrompt(session: Session) -> Element {
    let mut is_checking = use_signal(|| false);
    let is_signing_in = session.step.cloned() == Step::Start;
    let checking = is_checking();

    use_delay(is_checking, PROMPT_MS, move || {
        is_checking.set(false);
        session.confirm_prompt();
    });

    let mut cancel = move || {
        is_checking.set(false);
        session.cancel_prompt();
    };

    rsx! {
        Dialog {
            open: session.is_prompt_open.cloned(),
            on_open_change: move |next: bool| {
                if !next {
                    cancel();
                }
            },
            DialogContent { class: "max-w-xs", show_close_button: false,
                span { "aria-hidden": "true", class: "keycap-3d text-primary-ink mx-auto flex size-16 items-center justify-center rounded-2xl",
                    Swap { swap_key: checking.to_string(),
                        if checking {
                            LoaderCircleIcon { class: "size-7 animate-spin" }
                        } else {
                            FaceIdIcon { class: "size-7" }
                        }
                    }
                }
                DialogHeader { class: "items-center pr-0 text-center",
                    DialogTitle { {title_of(is_signing_in)} }
                    DialogDescription { aria_live: "polite", {line_of(checking)} }
                }
                div { class: "grid grid-cols-2 gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        onclick: move |_| cancel(),
                        "Cancel"
                    }
                    Button {
                        size: ButtonSize::Lg,
                        disabled: checking,
                        focusable_when_disabled: true,
                        onclick: move |_| is_checking.set(true),
                        "Unlock"
                    }
                }
            }
        }
    }
}
