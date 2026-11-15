use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::recipes::CONTROL_RECIPE;

const TEXTAREA: &str =
    "field-sizing-content max-h-[12lh] min-h-16 resize-none px-2.5 py-2 leading-normal";

fn forward<T: 'static>(event: Event<T>, handler: Option<EventHandler<Event<T>>>) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(event);
}

/// A field that grows with its content, up to twelve lines. Its other
/// attributes reach the `<textarea>` through `attributes`.
#[component]
pub fn Textarea(
    #[props(into)] class: Option<String>,
    /// The text the field starts with.
    #[props(into)]
    default_value: Option<String>,
    oninput: Option<EventHandler<FormEvent>>,
    onchange: Option<EventHandler<FormEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = textarea)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTROL_RECIPE, TEXTAREA, &caller_classes]);

    rsx! {
        textarea {
            "data-slot": "textarea",
            class: classes,
            oninput: move |event| forward(event, oninput),
            onchange: move |event| forward(event, onchange),
            onfocus: move |event| forward(event, onfocus),
            onblur: move |event| forward(event, onblur),
            onkeydown: move |event| forward(event, onkeydown),
            onkeyup: move |event| forward(event, onkeyup),
            onmounted: move |event| forward(event, onmounted),
            ..attributes,
            {default_value}
        }
    }
}
