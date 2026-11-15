//! The headless toggle group: Base UI's `ToggleGroup`, for Leptos. Its
//! toggles share a value, and one tab stop that the arrow keys, Home and
//! End move.
//!
//! ```ignore
//! use ndekoui_leptos::toggle::Toggle as TogglePrimitive;
//! use ndekoui_leptos::toggle_group::ToggleGroup as ToggleGroupPrimitive;
//!
//! view! {
//!     <ToggleGroupPrimitive default_value=vec!["list".to_string()] attr:aria-label="Layout">
//!         <TogglePrimitive value="list">"List"</TogglePrimitive>
//!         <TogglePrimitive value="board">"Board"</TogglePrimitive>
//!     </ToggleGroupPrimitive>
//! }
//! ```

use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::composite::{CompositeOptions, CompositeOrientation};
use ndekoui_core::toggle::{is_pressed_in_group, toggle_group_values};

use crate::button::presence;
use crate::composite::{Composite, use_composite};

/// What a toggle reads of the group it belongs to.
#[derive(Clone, Copy)]
pub(crate) struct ToggleGroupContext {
    values: Signal<Vec<String>>,
    disabled: Signal<bool>,
    set_value: Callback<(String, bool)>,
    composite: Composite,
}

impl ToggleGroupContext {
    /// Whether the group holds `value`, so its toggle is pressed.
    pub(crate) fn holds(self, value: &str) -> bool {
        self.values
            .with(|values| is_pressed_in_group(values, value))
    }

    /// Whether the whole group ignores the user.
    pub(crate) fn is_disabled(self) -> bool {
        self.disabled.get()
    }

    /// Takes the toggle `value`'s new state, as a toggle of the group is
    /// pressed or released.
    pub(crate) fn press(self, value: String, pressed: bool) {
        let change = (value, pressed);
        self.set_value.run(change);
    }

    /// The composite the group's toggles join.
    pub(crate) fn composite(self) -> Composite {
        self.composite
    }
}

/// The group the calling toggle belongs to, when there is one.
pub(crate) fn use_toggle_group() -> Option<ToggleGroupContext> {
    use_context::<ToggleGroupContext>()
}

/// Base UI's `ToggleGroup`: a `<div role="group">` whose toggles share a
/// value, with `data-orientation`, and `data-multiple` and `data-disabled`
/// while they hold.
///
/// It holds its own values from `default_value`, or follows `value` when
/// the caller holds them. A group without `multiple` keeps one toggle
/// pressed at most. Its toggles share one tab stop: the arrow keys along
/// `orientation`, Home and End move it, from the last toggle to the first
/// and back unless `loop_focus` is false. Other events and attributes reach
/// the `<div>` through `on:` and `attr:`.
#[component]
pub fn ToggleGroup(
    /// The values of the pressed toggles, when the caller holds them.
    #[prop(into, optional)]
    value: MaybeProp<Vec<String>>,
    /// The values of the toggles pressed at first, when the group holds
    /// them.
    #[prop(optional)]
    default_value: Vec<String>,
    /// Runs with the new values each time the user presses a toggle.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Vec<String>>>,
    /// Whether every toggle of the group ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the arrow keys go from the last toggle to the first, and
    /// back.
    #[prop(default = true)]
    loop_focus: bool,
    /// Which way the toggles lie, and so which arrow keys move between
    /// them.
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// Whether several toggles can be pressed at once.
    #[prop(into, optional)]
    multiple: Signal<bool>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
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
            // The group's toggles read it, and nothing beside the group.
            <Provider value=context>{children()}</Provider>
        </div>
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
