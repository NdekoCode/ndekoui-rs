use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SearchIcon, XIcon};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

const CLEAR: &str = "text-muted-foreground absolute end-1 top-1/2 size-6 -translate-y-1/2";

/// Focuses the field it is given the id of.
const FOCUS_FIELD: &str = r#"
const id = await dioxus.recv();
document.getElementById(id)?.focus();
"#;

fn focus_field(field_id: String) {
    let running = document::eval(FOCUS_FIELD);
    let _ = running.send(field_id);
}

/// A search field with a cross that clears it: Enter opens the first result, Escape clears the
/// search.
#[component]
pub fn SearchField(
    id: String,
    value: String,
    label: &'static str,
    placeholder: &'static str,
    #[props(default)] size: ControlSize,
    on_change: EventHandler<String>,
    on_enter: EventHandler<()>,
) -> Element {
    let has_query = !value.is_empty();
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            on_enter.call(());
            return;
        }
        let is_escape = key == Key::Escape;
        let clears = is_escape && has_query;
        if clears {
            event.prevent_default();
            event.stop_propagation();
            on_change.call(String::new());
        }
    };
    // The cross leaves with the search it cleared, so its field takes the focus back.
    let field_id = id.clone();
    let clear = move |_: MouseEvent| {
        on_change.call(String::new());
        focus_field(field_id.clone());
    };
    let label_for = id.clone();
    rsx! {
        div { class: "relative",
            label { r#for: label_for, class: "sr-only", "{label}" }
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
            Input {
                id,
                r#type: "search",
                size,
                autocomplete: "off",
                "spellcheck": "false",
                placeholder,
                value,
                on_value_change: move |next: String| on_change.call(next),
                onkeydown: press_key,
                class: "ps-8 pe-8",
            }
            if has_query {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Clear the search",
                    onclick: clear,
                    class: CLEAR,
                    XIcon { class: "size-3.5" }
                }
            }
        }
    }
}
