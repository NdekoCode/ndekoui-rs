use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

/// Focuses the field whose id it receives without scrolling, and selects its text.
const FOCUS_FIELD: &str = r#"
const id = await dioxus.recv();
const input = document.getElementById(id);
input?.focus({ preventScroll: true });
input?.select();
"#;

fn trimmed_of(draft: &str) -> String {
    let trimmed = draft.trim();
    trimmed.to_string()
}

/// The project's name in a field, selected and ready to type over: Save keeps the trimmed name,
/// Cancel or Escape leave it as it was.
#[component]
pub fn TitleEditor(
    title: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
) -> Element {
    let mut draft = use_signal(|| title);
    let field_id = use_id();
    let focus_id = field_id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let script = document::eval(FOCUS_FIELD);
        let _ = script.send(focus_id.clone());
    });
    let trimmed = trimmed_of(&draft.read());
    let cannot_save = trimmed.is_empty();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let next = trimmed_of(&draft.peek());
        if next.is_empty() {
            return;
        }
        on_save.call(next);
    };
    let cancel_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        on_cancel.call(());
    };
    let label_for = field_id.clone();
    rsx! {
        form {
            onsubmit: save,
            class: "flex min-w-0 flex-1 flex-wrap items-center gap-2 transition-opacity duration-150 starting:opacity-0",
            label { r#for: label_for, class: "sr-only", "Project name" }
            Input {
                id: field_id,
                size: ControlSize::Lg,
                autocomplete: "off",
                value: "{draft}",
                on_value_change: move |text: String| draft.set(text),
                onkeydown: cancel_on_escape,
                class: "min-w-[12rem] flex-1 font-semibold",
            }
            div { class: "flex items-center gap-2",
                Button { r#type: "submit", disabled: cannot_save, "Save" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
            }
        }
    }
}
