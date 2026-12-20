use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::composite::{CompositeOptions, CompositeOrientation};
use ndekoui_core::toggle::{is_pressed_in_group, toggle_group_values};

use crate::button::presence;
use crate::composite::{Composite, use_composite};

#[derive(Clone, Copy)]
pub(crate) struct ToggleGroupContext {
    values: Signal<Vec<String>>,
    disabled: Signal<bool>,
    set_value: Callback<(String, bool)>,
    composite: Composite,
}

impl ToggleGroupContext {
    pub(crate) fn holds(self, value: &str) -> bool {
        self.values
            .with(|values| is_pressed_in_group(values, value))
    }

    pub(crate) fn is_disabled(self) -> bool {
        self.disabled.get()
    }

    pub(crate) fn press(self, value: String, pressed: bool) {
        let change = (value, pressed);
        self.set_value.run(change);
    }

    pub(crate) fn composite(self) -> Composite {
        self.composite
    }
}

pub(crate) fn use_toggle_group() -> Option<ToggleGroupContext> {
    use_context::<ToggleGroupContext>()
}

#[component]
pub fn ToggleGroup(
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(default = true)] loop_focus: bool,
    #[prop(into, optional)] orientation: Signal<Orientation>,
    #[prop(into, optional)] multiple: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let own_values = RwSignal::new(default_value);
    let values = Signal::derive(move || {
        let held = value.get();
        held.unwrap_or_else(|| own_values.get())
    });
    let set_value = Callback::new(move |(toggled, pressed): (String, bool)| {
        let current = values.get_untracked();
        let is_multiple = multiple.get_untracked();
        let next = toggle_group_values(&current, &toggled, pressed, is_multiple);
        if let Some(callback) = on_value_change {
            callback.run(next.clone());
        }
        own_values.set(next);
    });
    let options = Signal::derive(move || {
        let current = orientation.get();
        composite_options_of(current, loop_focus)
    });
    let composite = use_composite(options);
    let context = ToggleGroupContext {
        values,
        disabled,
        set_value,
        composite,
    };

    let orientation_value = move || {
        let current = orientation.get();
        current.as_str()
    };
    let multiple_value = move || {
        let is_multiple = multiple.get();
        presence(is_multiple)
    };
    let disabled_value = move || {
        let is_disabled = disabled.get();
        presence(is_disabled)
    };
    let class_value = move || class.get();
    let key_down = move |event: leptos::ev::KeyboardEvent| {
        composite.key_down(&event);
    };

    view! {
        <div
            role="group"
            data-orientation=orientation_value
            data-multiple=multiple_value
            data-disabled=disabled_value
            class=class_value
            on:keydown=key_down
        >
            <Provider value=context>{children()}</Provider>
        </div>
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
