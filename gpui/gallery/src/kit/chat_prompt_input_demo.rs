use ndekoui_gpui::icons::PaperclipIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputAction, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};

const REPLY_DELAY_MS: u64 = 2000;

fn attach_look() -> Look {
    let variant_looks = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    cn([
        variant_looks,
        Look::new().text_color(theme().muted_foreground),
    ])
}

pub struct PromptInputDemo {
    key: Key,
}

component!(PromptInputDemo);
ndekoui_gpui::default_new!(PromptInputDemo);

#[allow(dead_code)]
impl PromptInputDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PromptInputDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, String::new);
        let is_loading = use_signal(window, cx, || false);
        let reply_timer = use_timeouts(window, cx);
        let send = {
            let reply_timer = reply_timer.clone();
            move |_| {
                let text = draft.read().trim().to_string();
                if text.is_empty() {
                    return;
                }
                draft.set(String::new());
                is_loading.set(true);
                reply_timer.clear_all();
                reply_timer.schedule(move || is_loading.set(false), REPLY_DELAY_MS);
            }
        };
        let stop = move |_| {
            reply_timer.clear_all();
            is_loading.set(false);
        };
        let change_draft = move |next_value: String| draft.set(next_value);

        PromptInput::new()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .value(draft())
            .on_value_change(change_draft)
            .on_submit(send)
            .is_loading(is_loading())
            .child(
                PromptInputTextarea::new()
                    .aria_label("Prompt")
                    .placeholder("Ask about this project"),
            )
            .child(
                PromptInputActions::new()
                    .look(Look::new().justify_between().gap_2().pt_1())
                    .child(
                        PromptInputAction::new()
                            .tooltip("Attach files")
                            .trigger_look(attach_look())
                            .aria_label("Attach files")
                            .child(PaperclipIcon::new()),
                    )
                    .child(PromptInputSubmit::new().on_stop(stop)),
            )
    }
}
