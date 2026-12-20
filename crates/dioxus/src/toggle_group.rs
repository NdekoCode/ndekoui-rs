use dioxus::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::composite::{CompositeOptions, CompositeOrientation};
use ndekoui_core::toggle::{is_pressed_in_group, toggle_group_values};

use crate::button::presence;
use crate::composite::{Composite, use_composite};

#[derive(Clone, Copy)]
pub(crate) struct ToggleGroupContext {
    values: Memo<Vec<String>>,
    disabled: Memo<bool>,
    set_value: Callback<(String, bool)>,
    composite: Composite,
}

impl ToggleGroupContext {
    pub(crate) fn holds(self, value: &str) -> bool {
        let values = self.values.read();
        is_pressed_in_group(&values, value)
    }

    pub(crate) fn is_disabled(self) -> bool {
        let disabled = self.disabled;
        disabled()
    }

    pub(crate) fn press(self, value: String, pressed: bool) {
        let change = (value, pressed);
        self.set_value.call(change);
    }

    pub(crate) fn composite(self) -> Composite {
        self.composite
    }
}

pub(crate) fn use_toggle_group() -> Option<ToggleGroupContext> {
    try_use_context::<ToggleGroupContext>()
}

#[component]
pub fn ToggleGroup(
    value: Option<Vec<String>>,
    #[props(default)] default_value: Vec<String>,
    on_value_change: Option<EventHandler<Vec<String>>>,
    #[props(default)] disabled: bool,
    #[props(default = true)] loop_focus: bool,
    #[props(default)] orientation: Orientation,
    #[props(default)] multiple: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut own_values = use_signal(|| default_value.clone());
    let values = use_memo(use_reactive((&value,), move |(value,)| {
        let own = own_values();
        value.unwrap_or(own)
    }));
    let is_disabled = use_memo(use_reactive((&disabled,), move |(disabled,)| disabled));
    let set_value = use_callback(move |(toggled, pressed): (String, bool)| {
        let current = values.peek();
        let next = toggle_group_values(&current, &toggled, pressed, multiple);
        drop(current);
        if let Some(handler) = on_value_change {
            handler.call(next.clone());
        }
        own_values.set(next);
    });
    let options = composite_options_of(orientation, loop_focus);
    let composite = use_composite(options);
    use_context_provider(|| ToggleGroupContext {
        values,
        disabled: is_disabled,
        set_value,
        composite,
    });

    let orientation_value = orientation.as_str();
    let multiple_value = presence(multiple);
    let disabled_value = presence(disabled);

    rsx! {
        div {
            role: "group",
            "data-orientation": orientation_value,
            "data-multiple": multiple_value,
            "data-disabled": disabled_value,
            class,
            onkeydown: move |event| composite.key_down(event),
            ..attributes,
            {children}
        }
    }
}

fn composite_options_of(orientation: Orientation, loop_focus: bool) -> CompositeOptions {
    let along = composite_orientation_of(orientation);
    CompositeOptions {
        orientation: along,
        loops: loop_focus,
        home_and_end: true,
        rtl: false,
        ignores_modifiers: false,
    }
}

fn composite_orientation_of(orientation: Orientation) -> CompositeOrientation {
    match orientation {
        Orientation::Horizontal => CompositeOrientation::Horizontal,
        Orientation::Vertical => CompositeOrientation::Vertical,
    }
}
