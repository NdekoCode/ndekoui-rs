//! The checkbox, the switch and the radio of Base UI 1.9.0, without a DOM:
//! each draws a `<span>` that acts as a button beside a hidden `<input>`,
//! with the attributes and the keys of `ndekoui_core::button` for an element
//! that is not a `<button>`, and one change per control on Enter.

use crate::button::{
    ButtonElement, ButtonState, KeyEvent, KeyResponse, button_attributes, key_down, key_up,
};

const ENTER: &str = "Enter";
const TRUE: &str = "true";
const FALSE: &str = "false";
const MIXED: &str = "mixed";
const PRESENT: &str = "";

/// The control a `<span>` stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckableControl {
    /// A checkbox: Enter sends its form instead of ticking it.
    Checkbox,
    /// A switch: Enter turns it, as a button's click does.
    Switch,
    /// A radio: only Space picks it.
    Radio,
}

impl CheckableControl {
    /// The control's `role`.
    pub fn role(self) -> &'static str {
        match self {
            Self::Checkbox => "checkbox",
            Self::Switch => "switch",
            Self::Radio => "radio",
        }
    }
}

/// The state a control and its indicator or thumb draw as attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckableState {
    /// Whether the control is on: ticked, turned on or picked.
    pub checked: bool,
    /// Whether a checkbox is neither ticked nor clear. It wins over
    /// `checked` in the attributes.
    pub indeterminate: bool,
    /// Whether the control ignores the user.
    pub disabled: bool,
    /// Whether the control shows its state without letting the user change
    /// it.
    pub read_only: bool,
    /// Whether a form needs the control on.
    pub required: bool,
}

impl CheckableState {
    /// `aria-checked`: `mixed` for a checkbox that is neither ticked nor
    /// clear.
    pub fn aria_checked(self) -> &'static str {
        if self.indeterminate {
            return MIXED;
        }
        bool_text(self.checked)
    }

    /// `data-checked`, present while the control is on, unless a checkbox
    /// is indeterminate, as Base UI writes it.
    pub fn data_checked(self) -> Option<&'static str> {
        let shows_checked = self.checked && !self.indeterminate;
        presence(shows_checked)
    }

    /// `data-unchecked`, present while the control is off, unless a
    /// checkbox is indeterminate.
    pub fn data_unchecked(self) -> Option<&'static str> {
        let shows_unchecked = !self.checked && !self.indeterminate;
        presence(shows_unchecked)
    }

    /// `data-indeterminate`.
    pub fn data_indeterminate(self) -> Option<&'static str> {
        presence(self.indeterminate)
    }

    /// `data-disabled`.
    pub fn data_disabled(self) -> Option<&'static str> {
        presence(self.disabled)
    }

    /// `data-readonly`.
    pub fn data_readonly(self) -> Option<&'static str> {
        presence(self.read_only)
    }

    /// `data-required`.
    pub fn data_required(self) -> Option<&'static str> {
        presence(self.required)
    }

    /// `aria-readonly`, present while the control is read-only.
    pub fn aria_readonly(self) -> Option<&'static str> {
        announced(self.read_only)
    }

    /// `aria-required`, present while a form needs the control on.
    pub fn aria_required(self) -> Option<&'static str> {
        announced(self.required)
    }

    /// `tabindex`: 0, or -1 while the control is disabled.
    pub fn tab_index(self) -> i32 {
        let state = state_of(self.disabled);
        let attributes = button_attributes(ButtonElement::Other, state);
        attributes.tab_index
    }

    /// `aria-disabled`, present while the control is disabled.
    pub fn aria_disabled(self) -> Option<&'static str> {
        let state = state_of(self.disabled);
        let attributes = button_attributes(ButtonElement::Other, state);
        let is_announced = attributes.aria_disabled?;
        Some(bool_text(is_announced))
    }

    /// Whether a checkbox draws its indicator: while it is ticked or
    /// indeterminate.
    pub fn shows_indicator(self) -> bool {
        self.checked || self.indeterminate
    }

    /// Whether a click leaves the control as it is.
    pub fn ignores_clicks(self) -> bool {
        self.read_only || self.disabled
    }
}

/// What the part does with a `keydown` on the control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckableKeyResponse {
    /// Calls `preventDefault` on the event.
    pub prevent_default: bool,
    /// Clicks the control, which ticks, turns or picks it.
    pub click: bool,
    /// Clicks the default button of the hidden input's form, once the event
    /// has gone through the page.
    pub submits_form: bool,
}

/// What the part does with a `keydown`. A disabled control ignores keys.
/// Space only stops the page from scrolling: the control clicks when the
/// key is released.
pub fn checkable_key_down(
    control: CheckableControl,
    disabled: bool,
    event: KeyEvent,
) -> CheckableKeyResponse {
    if disabled {
        return CheckableKeyResponse::default();
    }
    let is_enter = event.key == ENTER;
    let is_own_enter = event.on_element && is_enter;
    if is_own_enter {
        return enter_key_down(control, event);
    }
    let state = state_of(disabled);
    let response = key_down(ButtonElement::Other, state, event);
    CheckableKeyResponse {
        prevent_default: response.prevent_default,
        click: response.click,
        submits_form: false,
    }
}

/// Enter: a checkbox sends its form, a radio does nothing, and a switch
/// clicks, as a button does.
fn enter_key_down(control: CheckableControl, event: KeyEvent) -> CheckableKeyResponse {
    match control {
        CheckableControl::Checkbox => CheckableKeyResponse {
            prevent_default: true,
            click: false,
            submits_form: !event.default_prevented,
        },
        CheckableControl::Radio => CheckableKeyResponse {
            prevent_default: true,
            click: false,
            submits_form: false,
        },
        CheckableControl::Switch => {
            let state = state_of(false);
            let response = key_down(ButtonElement::Other, state, event);
            CheckableKeyResponse {
                prevent_default: response.prevent_default,
                click: response.click,
                submits_form: false,
            }
        }
    }
}

/// What the part does with a `keyup`: the control clicks when Space is
/// released on it, unless it is disabled or a handler prevented the key.
pub fn checkable_key_up(disabled: bool, event: KeyEvent) -> KeyResponse {
    let state = state_of(disabled);
    key_up(ButtonElement::Other, state, event)
}

fn state_of(disabled: bool) -> ButtonState {
    ButtonState {
        disabled,
        focusable_when_disabled: false,
    }
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}

/// `"true"` while `is_set`, else no attribute, as React drops
/// `aria-readonly={false || undefined}`.
fn announced(is_set: bool) -> Option<&'static str> {
    if is_set {
        return Some(TRUE);
    }
    None
}

fn presence(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some(PRESENT);
    }
    None
}
