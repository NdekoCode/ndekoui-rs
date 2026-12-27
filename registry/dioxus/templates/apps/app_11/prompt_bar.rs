use dioxus::prelude::*;
use ndekoui_dioxus::icons::{DiceIcon, SlidersIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::model::Studio;

#[component]
pub fn PromptBar(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let prompt = studio.read().prompt.clone();
    let error = studio.read().prompt_error.clone();
    let has_error = error.is_some();
    let is_running = studio.read().is_running();
    let cost = studio.read().cost_label();
    let send_on_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        let is_new_line = event.modifiers().shift();
        if !is_enter || is_new_line {
            return;
        }
        event.prevent_default();
        studio.write().generate();
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        studio.write().generate();
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "surface-raised mx-auto flex w-full max-w-2xl flex-col gap-1 rounded-2xl p-2",
            div { onkeydown: send_on_enter,
                Textarea {
                    value: prompt,
                    rows: "2",
                    aria_label: "Describe the picture",
                    aria_invalid: "{has_error}",
                    placeholder: "Describe the picture",
                    on_value_change: move |text: String| studio.write().change_prompt(text),
                    class: "min-h-14 resize-none border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent",
                }
            }
            div { class: "px-2",
                ErrorPresence { error }
            }
            div { class: "flex items-center gap-1",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Settings",
                    onclick: move |_| studio.write().is_settings_open = true,
                    class: "@4xl:hidden",
                    SlidersIcon {}
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Fill in an idea",
                    onclick: move |_| studio.write().take_idea(),
                    DiceIcon {}
                }
                span { class: "text-muted-foreground min-w-0 flex-1 truncate px-1 text-xs tabular-nums", "{cost}" }
                if is_running {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| studio.write().cancel(),
                        "Cancel"
                    }
                } else {
                    // NOTE: both buttons are one component to Dioxus, which panics when a handler appears.
                    Button { r#type: "submit", onclick: |_| {}, "Draw" }
                }
            }
        }
    }
}
