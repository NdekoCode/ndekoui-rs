use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::input::Input as InputPrimitive;

use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};

const FILE_INPUT: &str = "file:me-2 file:inline-flex file:h-full file:border-0 file:bg-transparent file:text-[13px] file:font-medium file:text-foreground";

const SEARCH_INPUT: &str = "[&::-webkit-search-cancel-button]:appearance-none [&::-webkit-search-decoration]:appearance-none";

/// A text field on the shared control recipe, in three sizes. Its other
/// attributes, such as `type` and `placeholder`, reach the `<input>` through
/// `attributes`.
#[component]
pub fn Input(
    #[props(default)] size: ControlSize,
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(default)] disabled: bool,
    #[props(into)] default_value: Option<String>,
    #[props(into)] value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    oninput: Option<EventHandler<FormEvent>>,
    onchange: Option<EventHandler<FormEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onclick: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let size_classes = size.class();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        CONTROL_RECIPE,
        size_classes,
        FILE_INPUT,
        SEARCH_INPUT,
        &caller_classes,
    ]);

    rsx! {
        InputPrimitive {
            class: classes,
            id,
            disabled,
            default_value,
            value,
            on_value_change,
            oninput,
            onchange,
            onfocus,
            onblur,
            onkeydown,
            onkeyup,
            onclick,
            onpointerdown,
            onmounted,
            attributes,
            "data-slot": "input",
        }
    }
}
