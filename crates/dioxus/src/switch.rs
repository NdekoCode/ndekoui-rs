//! The headless switch: Base UI's `Switch`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::switch::{Switch, SwitchThumb};
//!
//! rsx! {
//!     label {
//!         Switch { default_checked: true, SwitchThumb {} }
//!         "Show weekends"
//!     }
//! }
//! ```

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::checkable::{CheckableControl, CheckableState};

use crate::checkable::{
    hidden_input_style, key_down_on_control, key_up_on_control, tell_change, use_input_attributes,
    use_labelled_by,
};
use crate::id::use_id;

const CONTROL: CheckableControl = CheckableControl::Switch;

/// What a switch tells its thumb.
#[derive(Clone, Copy)]
struct SwitchContext {
    state: Memo<CheckableState>,
}

/// Base UI's `Switch.Root`: a `<span role="switch">` that acts as a
/// button, beside a hidden `<input type="checkbox">` that holds the value
/// for a form and that a `<label>` names. Space and Enter turn it.
///
/// `checked` makes the switch show the caller's state, and
/// `default_checked` gives the state it starts with. Its `<label>`, around it
/// or pointing at `id`, names it through `aria-labelledby`. Other attributes
/// reach the `<span>` through `attributes`.
#[component]
pub fn Switch(
    /// `id` of the hidden input, which a `<label for>` points at, in place
    /// of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// Whether the switch is on, held by the caller.
    checked: Option<bool>,
    /// Whether the switch starts on, when the caller does not hold its
    /// state.
    #[props(default)]
    default_checked: bool,
    /// Whether the switch ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the switch shows its state without letting the user change
    /// it.
    #[props(default)]
    read_only: bool,
    /// Whether a form needs the switch on.
    #[props(default)]
    required: bool,
    /// The name of the hidden input, for a form.
    #[props(into)]
    name: Option<String>,
    /// The value of the hidden input, for a form.
    #[props(into)]
    value: Option<String>,
    /// Runs with the new state each time the user turns the switch.
    on_checked_change: Option<EventHandler<bool>>,
    /// The classes of the `<span>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The thumb, drawn inside the `<span>`.
    children: Element,
) -> Element {
    let root_id = use_id();
    let made_input_id = use_id();
    let input_id = id.unwrap_or(made_input_id);
    let mut held = use_signal(|| default_checked);
    // Read on every render, so a change the caller holds back redraws the
    // input with the caller's state.
    let held_checked = held();
    let is_checked = checked.unwrap_or(held_checked);
    let current = CheckableState {
        checked: is_checked,
        indeterminate: false,
        disabled,
        read_only,
        required,
    };
    let state = use_memo(use_reactive((&current,), |(current,)| current));
    use_context_provider(|| SwitchContext { state });
    let mut span_mounted = use_signal(|| None::<Rc<MountedData>>);
    let labelled_by = use_labelled_by(input_id.clone(), &attributes);
    use_input_attributes(input_id.clone(), is_checked, disabled);

    let input_style = hidden_input_style(name.is_some());
    let click = move |event: MouseEvent| {
        event.prevent_default();
        let ignores_click = current.ignores_clicks();
        if ignores_click {
            return;
        }
        let next = !current.checked;
        tell_change(on_checked_change, next);
        held.set(next);
    };
    let key_input_id = input_id.clone();
    let key_down = move |event: KeyboardEvent| {
        key_down_on_control(CONTROL, current, &event, &key_input_id);
    };
    let key_up = move |event: KeyboardEvent| key_up_on_control(current, &event);
    let change = move |event: FormEvent| {
        let next = event.checked();
        tell_change(on_checked_change, next);
        held.set(next);
    };
    // A click on the input comes from its label: it changes the input on
    // its own, unless the switch ignores clicks, and stops there, so the
    // page sees the label's click only.
    let input_click = move |event: MouseEvent| {
        event.stop_propagation();
        let ignores_click = current.ignores_clicks();
        if ignores_click {
            event.prevent_default();
        }
    };
    let focus_control = move |_: FocusEvent| {
        let mounted = span_mounted();
        let Some(mounted) = mounted else {
            return;
        };
        spawn(async move {
            let _ = mounted.set_focus(true).await;
        });
    };

    rsx! {
        span {
            id: root_id,
            role: CONTROL.role(),
            tabindex: current.tab_index(),
            "aria-checked": current.aria_checked(),
            "aria-readonly": current.aria_readonly(),
            "aria-required": current.aria_required(),
            "aria-disabled": current.aria_disabled(),
            "aria-labelledby": labelled_by(),
            "data-checked": current.data_checked(),
            "data-unchecked": current.data_unchecked(),
            "data-disabled": current.data_disabled(),
            "data-readonly": current.data_readonly(),
            "data-required": current.data_required(),
            class,
            onclick: click,
            onkeydown: key_down,
            onkeyup: key_up,
            onmounted: move |event: MountedEvent| span_mounted.set(Some(event.data())),
            ..attributes,
            {children}
        }
        input {
            r#type: "checkbox",
            id: input_id,
            tabindex: "-1",
            "aria-hidden": "true",
            style: input_style,
            checked: is_checked,
            disabled,
            required,
            name,
            value,
            onchange: change,
            onclick: input_click,
            onfocus: focus_control,
        }
    }
}

/// Base UI's `Switch.Thumb`: the `<span>` that slides with the switch's
/// state, with the switch's state attributes for its styles. Other
/// attributes reach the `<span>` through `attributes`. Children, such as
/// icons, are drawn inside it.
#[component]
pub fn SwitchThumb(
    /// The classes of the `<span>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<SwitchContext>();
    let state = (context.state)();

    rsx! {
        span {
            class,
            "data-checked": state.data_checked(),
            "data-unchecked": state.data_unchecked(),
            "data-disabled": state.data_disabled(),
            "data-readonly": state.data_readonly(),
            "data-required": state.data_required(),
            ..attributes,
            {children}
        }
    }
}
