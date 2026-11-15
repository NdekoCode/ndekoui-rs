//! The headless toggle group: Base UI's `ToggleGroup`, for Dioxus. Its
//! toggles share a value, and one tab stop that the arrow keys, Home and
//! End move.
//!
//! ```ignore
//! use ndekoui_dioxus::toggle::Toggle as TogglePrimitive;
//! use ndekoui_dioxus::toggle_group::ToggleGroup as ToggleGroupPrimitive;
//!
//! rsx! {
//!     ToggleGroupPrimitive { default_value: vec!["list".to_string()], aria_label: "Layout",
//!         TogglePrimitive { value: "list", "List" }
//!         TogglePrimitive { value: "board", "Board" }
//!     }
//! }
//! ```

use dioxus::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::composite::{CompositeOptions, CompositeOrientation};
use ndekoui_core::toggle::{is_pressed_in_group, toggle_group_values};

use crate::button::presence;
use crate::composite::{Composite, use_composite};

/// What a toggle reads of the group it belongs to.
#[derive(Clone, Copy)]
pub(crate) struct ToggleGroupContext {
    values: Memo<Vec<String>>,
    disabled: Memo<bool>,
    set_value: Callback<(String, bool)>,
    composite: Composite,
}

impl ToggleGroupContext {
    /// Whether the group holds `value`, so its toggle is pressed.
    pub(crate) fn holds(self, value: &str) -> bool {
        let values = self.values.read();
        is_pressed_in_group(&values, value)
    }

    /// Whether the whole group ignores the user.
    pub(crate) fn is_disabled(self) -> bool {
        let disabled = self.disabled;
        disabled()
    }

    /// Takes the toggle `value`'s new state, as a toggle of the group is
    /// pressed or released.
    pub(crate) fn press(self, value: String, pressed: bool) {
        let change = (value, pressed);
        self.set_value.call(change);
    }

    /// The composite the group's toggles join.
    pub(crate) fn composite(self) -> Composite {
        self.composite
    }
}

/// The group the calling toggle belongs to, when there is one.
pub(crate) fn use_toggle_group() -> Option<ToggleGroupContext> {
    try_use_context::<ToggleGroupContext>()
}

/// Base UI's `ToggleGroup`: a `<div role="group">` whose toggles share a
/// value, with `data-orientation`, and `data-multiple` and `data-disabled`
/// while they hold.
///
/// It holds its own values from `default_value`, or follows `value` when
/// the caller holds them. A group without `multiple` keeps one toggle
/// pressed at most. Its toggles share one tab stop: the arrow keys along
/// `orientation`, Home and End move it, from the last toggle to the first
/// and back unless `loop_focus` is false. Other attributes reach the
/// `<div>` through `attributes`.
#[component]
pub fn ToggleGroup(
    /// The values of the pressed toggles, when the caller holds them.
    value: Option<Vec<String>>,
    /// The values of the toggles pressed at first, when the group holds
    /// them.
    #[props(default)]
    default_value: Vec<String>,
    /// Runs with the new values each time the user presses a toggle.
    on_value_change: Option<EventHandler<Vec<String>>>,
    /// Whether every toggle of the group ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the arrow keys go from the last toggle to the first, and
    /// back.
    #[props(default = true)]
    loop_focus: bool,
    /// Which way the toggles lie, and so which arrow keys move between
    /// them.
    #[props(default)]
    orientation: Orientation,
    /// Whether several toggles can be pressed at once.
    #[props(default)]
    multiple: bool,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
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

/// The keyboard map Base UI gives a toggle group's composite: the arrows
/// along the group, Home and End.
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
