//! The demo of chat-prompt-input, as `app/kit/_demos/chat-live.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PaperclipIcon;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputAction, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};

const REPLY_DELAY_MS: u64 = 2000;

/// The look of the demo's attach button.
fn attach_class() -> String {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    cn(&[&variant_classes, "text-muted-foreground"])
}

/// A composer whose Send turns into Stop while a pretend reply loads for
/// two seconds.
#[component]
pub fn PromptInputDemo() -> Element {
    let mut draft = use_signal(String::new);
    let mut is_loading = use_signal(|| false);
    let reply_timer = use_timeouts();
    let send = move |_| {
        let text = draft.read().trim().to_string();
        if text.is_empty() {
            return;
        }
        draft.set(String::new());
        is_loading.set(true);
        reply_timer.clear_all();
        reply_timer.schedule(move || is_loading.set(false), REPLY_DELAY_MS);
    };
    let stop = move |_| {
        reply_timer.clear_all();
        is_loading.set(false);
    };
    let change_draft = move |next_value: String| draft.set(next_value);

    rsx! {
        PromptInput {
            value: draft(),
            on_value_change: change_draft,
            on_submit: send,
            is_loading: is_loading(),
            class: "w-full max-w-md",
            PromptInputTextarea { aria_label: "Prompt", placeholder: "Ask about this project" }
            PromptInputActions { class: "justify-between gap-2 pt-1",
                PromptInputAction {
                    tooltip: "Attach files",
                    trigger_class: attach_class(),
                    aria_label: "Attach files",
                    PaperclipIcon {}
                }
                PromptInputSubmit { on_stop: stop }
            }
        }
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> Element {
    rsx! {
        PromptInputDemo {}
    }
}
