const BUTTON: &str = "button";
const ENTER: &str = "Enter";
const SPACE: &str = " ";
const TAB: &str = "Tab";
const IN_TAB_ORDER: i32 = 0;
const OUT_OF_TAB_ORDER: i32 = -1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonElement {
    #[default]
    Native,
    Link,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonState {
    pub disabled: bool,
    pub focusable_when_disabled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonAttributes {
    pub button_type: Option<&'static str>,
    pub role: Option<&'static str>,
    pub tab_index: i32,
    pub disabled: bool,
    pub aria_disabled: Option<bool>,
    pub data_disabled: bool,
}

pub fn button_attributes(element: ButtonElement, state: ButtonState) -> ButtonAttributes {
    let is_native = element == ButtonElement::Native;

    ButtonAttributes {
        button_type: type_of(is_native),
        role: role_of(is_native),
        tab_index: tab_index_of(is_native, state),
        disabled: disabled_attribute_of(is_native, state),
        aria_disabled: aria_disabled_of(is_native, state),
        data_disabled: state.disabled,
    }
}

fn type_of(is_native: bool) -> Option<&'static str> {
    if is_native {
        return Some(BUTTON);
    }
    None
}

fn role_of(is_native: bool) -> Option<&'static str> {
    if is_native {
        return None;
    }
    Some(BUTTON)
}

fn tab_index_of(is_native: bool, state: ButtonState) -> i32 {
    let is_other_element = !is_native;
    let is_unreachable = state.disabled && !state.focusable_when_disabled;
    if is_other_element && is_unreachable {
        return OUT_OF_TAB_ORDER;
    }
    IN_TAB_ORDER
}

fn disabled_attribute_of(is_native: bool, state: ButtonState) -> bool {
    let uses_attribute = is_native && !state.focusable_when_disabled;
    uses_attribute && state.disabled
}

fn aria_disabled_of(is_native: bool, state: ButtonState) -> Option<bool> {
    let is_focusable_button = is_native && state.focusable_when_disabled;
    let is_disabled_other = !is_native && state.disabled;
    let announces = is_focusable_button || is_disabled_other;
    if announces {
        return Some(state.disabled);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressEvent {
    Click,
    PointerDown,
    MouseDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressResponse {
    pub prevent_default: bool,
    pub calls_handler: bool,
}

pub fn press(state: ButtonState, event: PressEvent) -> PressResponse {
    if !state.disabled {
        return PressResponse {
            prevent_default: false,
            calls_handler: true,
        };
    }
    let is_mouse_down = event == PressEvent::MouseDown;
    PressResponse {
        prevent_default: !is_mouse_down,
        calls_handler: false,
    }
}

pub fn calls_key_handlers(state: ButtonState) -> bool {
    !state.disabled
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent<'a> {
    pub key: &'a str,
    pub on_element: bool,
    pub default_prevented: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyResponse {
    pub prevent_default: bool,
    pub click: bool,
}

pub fn key_down(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    if state.disabled {
        return disabled_key_down(state, event);
    }
    match element {
        ButtonElement::Native => KeyResponse::default(),
        ButtonElement::Link => link_key_down(event),
        ButtonElement::Other => other_key_down(event),
    }
}

fn disabled_key_down(state: ButtonState, event: KeyEvent) -> KeyResponse {
    let is_tab = event.key == TAB;
    let stops_key = state.focusable_when_disabled && !is_tab;
    KeyResponse {
        prevent_default: stops_key,
        click: false,
    }
}

fn link_key_down(event: KeyEvent) -> KeyResponse {
    let is_space = event.key == SPACE;
    let stops_scroll = event.on_element && is_space;
    KeyResponse {
        prevent_default: stops_scroll,
        click: false,
    }
}

fn other_key_down(event: KeyEvent) -> KeyResponse {
    let is_enter = event.key == ENTER;
    let is_space = event.key == SPACE;
    let is_activation_key = is_enter || is_space;
    let activates = event.on_element && is_activation_key;
    if !activates {
        return KeyResponse::default();
    }
    if event.default_prevented {
        return KeyResponse::default();
    }
    KeyResponse {
        prevent_default: true,
        click: is_enter,
    }
}

pub fn key_up(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    if state.disabled {
        return KeyResponse::default();
    }
    let is_space = event.key == SPACE;
    let is_own_space = event.on_element && is_space;
    let activates_itself = element != ButtonElement::Native;
    let is_allowed = !event.default_prevented;
    let clicks = is_own_space && activates_itself && is_allowed;
    KeyResponse {
        prevent_default: false,
        click: clicks,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositeButtonState {
    pub disabled: bool,
    pub focusable_when_disabled: Option<bool>,
}

impl CompositeButtonState {
    pub fn button_state(self) -> ButtonState {
        let focusable = self.focusable_when_disabled.unwrap_or(false);
        ButtonState {
            disabled: self.disabled,
            focusable_when_disabled: focusable,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositeButtonAttributes {
    pub button_type: Option<&'static str>,
    pub role: Option<&'static str>,
    pub disabled: bool,
    pub aria_disabled: Option<bool>,
    pub data_disabled: bool,
}

pub fn composite_button_attributes(
    element: ButtonElement,
    state: CompositeButtonState,
) -> CompositeButtonAttributes {
    let is_native = element == ButtonElement::Native;
    let keeps_focus = state.focusable_when_disabled != Some(false);
    let is_always_focusable = state.focusable_when_disabled == Some(true);

    CompositeButtonAttributes {
        button_type: type_of(is_native),
        role: role_of(is_native),
        disabled: composite_disabled_attribute_of(is_native, is_always_focusable, state),
        aria_disabled: composite_aria_disabled_of(is_native, keeps_focus, state),
        data_disabled: state.disabled,
    }
}

fn composite_disabled_attribute_of(
    is_native: bool,
    is_always_focusable: bool,
    state: CompositeButtonState,
) -> bool {
    let uses_attribute = is_native && !is_always_focusable;
    uses_attribute && state.disabled
}

fn composite_aria_disabled_of(
    is_native: bool,
    keeps_focus: bool,
    state: CompositeButtonState,
) -> Option<bool> {
    let is_announced_button = is_native && keeps_focus;
    let is_disabled_other = !is_native && state.disabled;
    let announces = is_announced_button || is_disabled_other;
    if announces {
        return Some(state.disabled);
    }
    None
}

pub fn composite_key_down(
    element: ButtonElement,
    state: CompositeButtonState,
    event: KeyEvent,
    navigates_text: bool,
) -> KeyResponse {
    if state.disabled {
        let button_state = state.button_state();
        return disabled_key_down(button_state, event);
    }
    let is_space = event.key == SPACE;
    let is_own_space = event.on_element && is_space;
    if is_own_space {
        return composite_space_down(event, navigates_text);
    }
    match element {
        ButtonElement::Native => KeyResponse::default(),
        ButtonElement::Link => KeyResponse::default(),
        ButtonElement::Other => other_key_down(event),
    }
}

fn composite_space_down(event: KeyEvent, navigates_text: bool) -> KeyResponse {
    let typeahead_took_key = event.default_prevented && navigates_text;
    if typeahead_took_key {
        return KeyResponse::default();
    }
    KeyResponse {
        prevent_default: true,
        click: true,
    }
}

pub fn composite_key_up(
    element: ButtonElement,
    state: CompositeButtonState,
    event: KeyEvent,
) -> KeyResponse {
    if state.disabled {
        return KeyResponse::default();
    }
    let is_space = event.key == SPACE;
    let is_native = element == ButtonElement::Native;
    let is_own_space = event.on_element && is_space;
    let stops_click = is_own_space && is_native;
    KeyResponse {
        prevent_default: stops_click,
        click: false,
    }
}
