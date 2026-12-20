//! `app/docs/text-morph/text-morph-input.tsx` of ndekoui.

use crate::components::core::text_morph::TextMorph;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;
use dioxus::prelude::*;

#[component]
pub fn TextMorphInput() -> Element {
    let mut text = use_signal(|| "Craft".to_string());

    rsx! {
        div { class: "flex flex-col items-center justify-end space-y-12",
            TextMorph { text: text(), class: "text-foreground text-5xl font-medium" }
            Input {
                size: ControlSize::Lg,
                r#type: "text",
                value: text(),
                on_value_change: move |next: String| text.set(next),
                aria_label: "Word to morph",
                placeholder: "Type a word",
            }
        }
    }
}
