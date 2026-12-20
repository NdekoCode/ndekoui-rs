use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SearchIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::SECTION;

/// The search over the questions, with a button and Escape to clear it.
#[component]
pub fn SearchField(
    query: String,
    list_id: String,
    is_clear_pressed: bool,
    on_type: EventHandler<String>,
    on_clear: EventHandler<()>,
) -> Element {
    let input_id = use_id();
    let has_query = !query.is_empty();
    let clear_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if !is_escape {
            return;
        }
        if !has_query {
            return;
        }
        event.prevent_default();
        on_clear.call(());
    };
    let pressed_look = pressed_quiet_of(is_clear_pressed);
    let clear_class = cn(&[
        "text-muted-foreground absolute end-1 top-1/2 -translate-y-1/2",
        pressed_look,
    ]);
    rsx! {
        div { class: "relative",
            label { r#for: input_id.clone(), class: "sr-only", "{SECTION.search_label}" }
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2" }
            Input {
                id: input_id.clone(),
                r#type: "search",
                size: ControlSize::Lg,
                autocomplete: "off",
                "spellcheck": "false",
                placeholder: SECTION.search_placeholder,
                aria_controls: list_id,
                value: query,
                on_value_change: move |value: String| on_type.call(value),
                onkeydown: clear_on_escape,
                class: "ps-9 pe-10",
            }
            if has_query {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Clear the search",
                    onclick: move |_| on_clear.call(()),
                    class: clear_class,
                    XIcon {}
                }
            }
        }
    }
}
