//! The demo of chat-prompt-input, as `app/kit/_demos/chat-live.tsx` draws
//! it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PaperclipIcon;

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
pub fn PromptInputDemo() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let is_loading = RwSignal::new(false);
    let reply_timer = use_timeouts();
    let send = move || {
        let text = draft.with(|value| value.trim().to_string());
        if text.is_empty() {
            return;
        }
        draft.set(String::new());
        is_loading.set(true);
        reply_timer.clear_all();
        reply_timer.schedule(move || is_loading.set(false), REPLY_DELAY_MS);
    };
    let stop = move || {
        reply_timer.clear_all();
        is_loading.set(false);
    };
    let current_draft = Signal::derive(move || Some(draft.get()));
    let change_draft = move |next_value: String| draft.set(next_value);

    view! {
        <PromptInput
            value=current_draft
            on_value_change=change_draft
            on_submit=send
            is_loading=is_loading
            class="w-full max-w-md"
        >
            <PromptInputTextarea attr:aria-label="Prompt" attr:placeholder="Ask about this project" />
            <PromptInputActions class="justify-between gap-2 pt-1">
                <PromptInputAction
                    tooltip="Attach files"
                    trigger_class=attach_class()
                    label="Attach files"
                >
                    <PaperclipIcon />
                </PromptInputAction>
                <PromptInputSubmit on_stop=stop />
            </PromptInputActions>
        </PromptInput>
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <PromptInputDemo /> }.into_any()
}
