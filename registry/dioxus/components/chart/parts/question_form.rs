use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

fn described_by_of(has_hint: bool, hint_id: &str) -> Option<String> {
    if has_hint {
        return Some(hint_id.to_string());
    }
    None
}

/// A field of one line and its button, with the hint an entry that gave nothing leaves under it.
#[component]
pub fn QuestionForm(
    #[props(into)] value: String,
    on_value_change: Callback<String>,
    on_submit: Callback<String>,
    /// What the field is for, for screen readers.
    #[props(into)]
    label: String,
    #[props(into)] placeholder: String,
    #[props(into)] submit_label: String,
    is_submit_disabled: bool,
    /// Shows the button held down, for a demonstration that presses it.
    is_submit_pressed: bool,
    /// Said under the field after an entry that gave nothing: what to try next.
    hint: Option<String>,
) -> Element {
    let field_id = use_id();
    let hint_id = use_id();
    let has_hint = hint.is_some();
    let described_by = described_by_of(has_hint, &hint_id);
    let submitted = value.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_submit.call(submitted.clone());
    };
    rsx! {
        form { onsubmit: submit, class: "flex items-center gap-2",
            label { r#for: "{field_id}", class: "sr-only", "{label}" }
            Input {
                id: "{field_id}",
                value,
                on_value_change,
                placeholder,
                autocomplete: "off",
                aria_describedby: described_by,
                class: "min-w-0 flex-1",
            }
            Button {
                r#type: "submit",
                disabled: is_submit_disabled,
                class: pressed_solid_of(is_submit_pressed),
                "{submit_label}"
            }
        }
        if let Some(hint) = hint {
            p {
                id: "{hint_id}",
                class: "text-muted-foreground text-xs text-pretty",
                "{hint}"
            }
        }
    }
}
