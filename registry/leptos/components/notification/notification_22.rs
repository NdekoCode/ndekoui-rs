use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::toast::{self, ToastId, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const TEXT_ACTION: &str = "h-auto px-0 text-[13px] leading-5";

/// The toast's content: the sent message with View and Undo.
#[component]
fn MessageSentToast(toast_id: ToastId) -> impl IntoView {
    let close = move |_| {
        toast::dismiss(toast_id.clone());
    };
    view! {
        <div class="flex w-full items-center gap-3 font-normal">
            <StatusOrb tone=StatusOrbTone::Success size=StatusOrbSize::Sm />
            <div class="flex grow items-center justify-between gap-4">
                <p class="text-foreground text-[13px] leading-5">"Message sent"</p>
                <div class="flex items-center gap-1.5 whitespace-nowrap">
                    <Button variant=ButtonVariant::Link size=ButtonSize::Sm class=TEXT_ACTION>
                        "View"
                    </Button>
                    <span aria-hidden="true" class="text-muted-foreground">
                        "·"
                    </span>
                    <Button
                        variant=ButtonVariant::Link
                        size=ButtonSize::Sm
                        class=TEXT_ACTION
                        on_click=close.clone()
                    >
                        "Undo"
                    </Button>
                </div>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Dismiss notification"
                class="text-muted-foreground -my-1 -me-1.5"
                on_click=close
            >
                <XIcon />
            </Button>
        </div>
    }
}

fn render_message_sent(toast_id: ToastId) -> impl IntoView {
    view! { <MessageSentToast toast_id=toast_id /> }
}

fn show_message_sent() {
    toast::custom(render_message_sent, ToastOptions::new());
}

/// A sent message in a custom toast with View and Undo.
#[component]
pub fn Notification22() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline on_click=move |_| show_message_sent()>
            "Show custom toast"
        </Button>
    }
}
