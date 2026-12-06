use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::toast::{self, ToastId, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const TEXT_ACTION: &str = "h-auto px-0 text-[13px] leading-5";

/// The toast's content: the sent message with View and Undo.
#[component]
fn MessageSentToast(toast_id: ToastId) -> Element {
    let undo_id = toast_id.clone();
    let undo = move |_| {
        toast::dismiss(undo_id.clone());
    };
    let close = move |_| {
        toast::dismiss(toast_id.clone());
    };
    rsx! {
        div { class: "flex w-full items-center gap-3 font-normal",
            StatusOrb { tone: StatusOrbTone::Success, size: StatusOrbSize::Sm }
            div { class: "flex grow items-center justify-between gap-4",
                p { class: "text-foreground text-[13px] leading-5", "Message sent" }
                div { class: "flex items-center gap-1.5 whitespace-nowrap",
                    Button {
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        class: TEXT_ACTION,
                        "View"
                    }
                    span { aria_hidden: "true", class: "text-muted-foreground", "·" }
                    Button {
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        class: TEXT_ACTION,
                        onclick: undo,
                        "Undo"
                    }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Dismiss notification",
                class: "text-muted-foreground -my-1 -me-1.5",
                onclick: close,
                XIcon {}
            }
        }
    }
}

fn render_message_sent(toast_id: ToastId) -> Element {
    rsx! {
        MessageSentToast { toast_id }
    }
}

fn show_message_sent() {
    toast::custom(render_message_sent, ToastOptions::new());
}

/// A sent message in a custom toast with View and Undo.
#[component]
pub fn Notification22() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            onclick: move |_| show_message_sent(),
            "Show custom toast"
        }
    }
}
