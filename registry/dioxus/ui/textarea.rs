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

/// Hands the field's text to `on_value_change`, then the event to
/// `oninput`.
fn change_value(
    event: FormEvent,
    on_value_change: Option<EventHandler<String>>,
    oninput: Option<EventHandler<FormEvent>>,
) {
    let text = event.value();
    if let Some(on_value_change) = on_value_change {
        on_value_change.call(text);
    }
    forward(event, oninput);
}

/// A field that grows with its content, up to twelve lines. Its other
/// attributes reach the `<textarea>` through `attributes`.
#[component]
pub fn Textarea(
    #[props(into)] class: Option<String>,
    /// The text the field starts with.
    #[props(into)]
    default_value: Option<String>,
    /// The text the field shows, for a field the caller controls.
    #[props(into)]
    value: Option<String>,
    /// Runs with the field's text each time the user changes it.
    on_value_change: Option<EventHandler<String>>,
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

    let Some(value) = value else {
        return rsx! {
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
        };
    };
    // The server writes the starting text as the field's content, as React
    // does; once mounted, the field's own value follows `value`.
    let starting_text = use_hook(|| value.clone());
    let mut is_mounted = use_signal(|| false);
    let shown_value = is_mounted().then_some(value);
    rsx! {
        textarea {
            "data-slot": "textarea",
            class: classes,
            value: shown_value,
            oninput: move |event| change_value(event, on_value_change, oninput),
            onchange: move |event| forward(event, onchange),
            onfocus: move |event| forward(event, onfocus),
            onblur: move |event| forward(event, onblur),
            onkeydown: move |event| forward(event, onkeydown),
            onkeyup: move |event| forward(event, onkeyup),
            onmounted: move |event| {
                is_mounted.set(true);
                forward(event, onmounted);
            },
            ..attributes,
            {starting_text}
        }
    }
}

