//! The headless checkbox: Base UI's `Checkbox`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::checkbox::{Checkbox, CheckboxIndicator};
//!
//! rsx! {
//!     label {
//!         Checkbox { default_checked: true, CheckboxIndicator { "✓" } }
//!         "Notify the team"
//!     }
//! }
//! ```

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::checkable::{CheckableControl, CheckableState};

use crate::checkable::{
    has_own_name, hidden_input_style, key_down_on_control, key_up_on_control, label_of_input,
};
use crate::id::use_id;
use crate::motion::use_transition_status;

const CONTROL: CheckableControl = CheckableControl::Checkbox;

/// What a checkbox tells its indicator.
#[derive(Clone, Copy)]
struct CheckboxContext {
    state: Memo<CheckableState>,
}

/// Base UI's `Checkbox.Root`: a `<span role="checkbox">` that acts as a
/// button, beside a hidden `<input type="checkbox">` that holds the value
/// for a form and that a `<label>` names.
///
/// `checked` makes the checkbox show the caller's state, and
/// `default_checked` gives the state it starts with. Its `<label>`, around it
/// or pointing at `id`, names it through `aria-labelledby`. Other attributes
/// reach the `<span>` through `attributes`.
#[component]
pub fn Checkbox(
    /// `id` of the hidden input, which a `<label for>` points at, in place
    /// of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// Whether the checkbox is ticked, held by the caller.
    checked: Option<bool>,
    /// Whether the checkbox starts ticked, when the caller does not hold
    /// its state.
    #[props(default)]
    default_checked: bool,
    /// Whether the checkbox is neither ticked nor clear.
    #[props(default)]
    indeterminate: bool,
    /// Whether the checkbox ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the checkbox shows its state without letting the user change
    /// it.
    #[props(default)]
    read_only: bool,
    /// Whether a form needs the checkbox ticked.
    #[props(default)]
    required: bool,
    /// The name of the hidden input, for a form.
    #[props(into)]
    name: Option<String>,
    /// The value of the hidden input, for a form.
    #[props(into)]
    value: Option<String>,
    /// Runs with the new state each time the user ticks or clears the
    /// checkbox.
    on_checked_change: Option<EventHandler<bool>>,
    /// The classes of the `<span>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The indicator, drawn inside the `<span>`.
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
        indeterminate,
        disabled,
        read_only,
        required,
    };
    let state = use_memo(use_reactive((&current,), |(current,)| current));
    use_context_provider(|| CheckboxContext { state });
    let mut span_mounted = use_signal(|| None::<Rc<MountedData>>);
    let mut labelled_by = use_signal(|| None::<String>);
    let is_named = has_own_name(&attributes);
    let label_source = input_id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        if is_named {
            return;
        }
        let source = label_source.clone();
        spawn(async move {
            let found = label_of_input(source).await;
            labelled_by.set(found);
        });
    });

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
    // its own, unless the checkbox ignores clicks, and stops there, so the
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
            "data-indeterminate": current.data_indeterminate(),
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

/// Base UI's `Checkbox.Indicator`: a `<span>` drawn while the checkbox is
/// ticked or indeterminate. It enters with `data-starting-style` and leaves
/// with `data-ending-style`, so its CSS transitions play, and carries the
/// checkbox's state attributes for its children's styles.
#[component]
pub fn CheckboxIndicator(
    /// Whether the indicator stays in the page while the checkbox is clear.
    #[props(default)]
    keep_mounted: bool,
    /// The classes of the `<span>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// What the indicator draws, such as a check and a dash.
    children: Element,
) -> Element {
    let context = use_context::<CheckboxContext>();
    let state = (context.state)();
    let transition = use_transition_status(state.shows_indicator());
    let is_mounted = transition.is_mounted();
    let is_drawn = keep_mounted || is_mounted;

    rsx! {
        if is_drawn {
            span {
                class,
                "data-checked": state.data_checked(),
                "data-unchecked": state.data_unchecked(),
                "data-indeterminate": state.data_indeterminate(),
                "data-disabled": state.data_disabled(),
                "data-readonly": state.data_readonly(),
                "data-required": state.data_required(),
                "data-starting-style": transition.starting_style(),
                "data-ending-style": transition.ending_style(),
                "data-ndekoui-transition": transition.mark(),
                onmounted: move |_| transition.on_mounted(),
                ..attributes,
                {children}
            }
        }
    }
}

fn tell_change(handler: Option<EventHandler<bool>>, next: bool) {
    let Some(handler) = handler else {
        return;
    };
    handler.call(next);
}
