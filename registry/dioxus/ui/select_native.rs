use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::lib::recipes::CONTROL_RECIPE;

const SELECT: &str = "peer cursor-pointer appearance-none";

const MULTIPLE_SELECT: &str = "[&_option:checked]:bg-foreground/5 py-1 *:px-2.5 *:py-1";

const SINGLE_SELECT: &str = "h-8 ps-2.5 pe-8";

const CHEVRON: &str = "text-muted-foreground peer-aria-invalid:text-destructive-ink pointer-events-none absolute inset-y-0 end-0 flex h-full w-8 items-center justify-center peer-disabled:opacity-50";

/// The classes that depend on whether the list shows every option.
fn layout_classes(multiple: bool) -> &'static str {
    if multiple {
        return MULTIPLE_SELECT;
    }
    SINGLE_SELECT
}

fn forward<T: 'static>(event: Event<T>, handler: Option<EventHandler<Event<T>>>) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(event);
}

/// The browser's `<select>` on the shared control recipe, with a chevron
/// when it shows one option at a time. Its `<option>` children come as
/// they are; mark the starting one with `selected`. Its other attributes,
/// such as `id` and `name`, reach the `<select>` through `attributes`.
#[component]
pub fn SelectNative(
    #[props(into)] class: Option<String>,
    /// Shows every option as a list, without the chevron.
    #[props(default)]
    multiple: bool,
    onchange: Option<EventHandler<FormEvent>>,
    oninput: Option<EventHandler<FormEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = select)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let layout = layout_classes(multiple);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTROL_RECIPE, SELECT, layout, &caller_classes]);
    let shows_chevron = !multiple;

    rsx! {
        div { class: "relative flex",
            select {
                "data-slot": "select-native",
                multiple,
                class: classes,
                onchange: move |event| forward(event, onchange),
                oninput: move |event| forward(event, oninput),
                onfocus: move |event| forward(event, onfocus),
                onblur: move |event| forward(event, onblur),
                onkeydown: move |event| forward(event, onkeydown),
                onmounted: move |event| forward(event, onmounted),
                ..attributes,
                {children}
            }
            if shows_chevron {
                span { class: CHEVRON,
                    ChevronDownIcon { class: "size-4" }
                }
            }
        }
    }
}
