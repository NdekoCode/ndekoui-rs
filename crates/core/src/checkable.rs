use crate::button::{
    ButtonElement, ButtonState, KeyEvent, KeyResponse, button_attributes, key_down, key_up,
};

const ENTER: &str = "Enter";
const TRUE: &str = "true";
const FALSE: &str = "false";
const MIXED: &str = "mixed";
const PRESENT: &str = "";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckableControl {
    Checkbox,
    Switch,
    Radio,
}

impl CheckableControl {
    pub fn role(self) -> &'static str {
        match self {
            Self::Checkbox => "checkbox",
            Self::Switch => "switch",
            Self::Radio => "radio",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckableState {
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
}

impl CheckableState {
    pub fn aria_checked(self) -> &'static str {
        if self.indeterminate {
            return MIXED;
        }
        bool_text(self.checked)
    }

    pub fn data_checked(self) -> Option<&'static str> {
        let shows_checked = self.checked && !self.indeterminate;
        presence(shows_checked)
    }

    pub fn data_unchecked(self) -> Option<&'static str> {
        let shows_unchecked = !self.checked && !self.indeterminate;
        presence(shows_unchecked)
    }

    pub fn data_indeterminate(self) -> Option<&'static str> {
        presence(self.indeterminate)
    }

    pub fn data_disabled(self) -> Option<&'static str> {
        presence(self.disabled)
    }

    pub fn data_readonly(self) -> Option<&'static str> {
        presence(self.read_only)
    }

    pub fn data_required(self) -> Option<&'static str> {
        presence(self.required)
    }

    pub fn aria_readonly(self) -> Option<&'static str> {
        announced(self.read_only)
    }

    pub fn aria_required(self) -> Option<&'static str> {
        announced(self.required)
    }

    pub fn tab_index(self) -> i32 {
        let state = state_of(self.disabled);
        let attributes = button_attributes(ButtonElement::Other, state);
        attributes.tab_index
    }

    pub fn aria_disabled(self) -> Option<&'static str> {
        let state = state_of(self.disabled);
        let attributes = button_attributes(ButtonElement::Other, state);
        let is_announced = attributes.aria_disabled?;
        Some(bool_text(is_announced))
    }

    pub fn shows_indicator(self) -> bool {
        self.checked || self.indeterminate
    }

    pub fn ignores_clicks(self) -> bool {
        self.read_only || self.disabled
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckableKeyResponse {
    pub prevent_default: bool,
    pub click: bool,
    pub submits_form: bool,
}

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
