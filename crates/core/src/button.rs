//! The button of Base UI 1.9.0, without a DOM: the attributes a button
//! carries, and what happens to each press and each key. The `Button` part
//! of each flavour applies these answers to its element.
//!
//! A button on its own follows `button_attributes`, `key_down` and `key_up`.
//! A button inside a composite widget, such as a toggle in a toggle group or
//! a tab in a tab list, follows the `composite_` rules: the composite gives
//! its tab stop, and Space clicks it as soon as it is pressed.

const BUTTON: &str = "button";
const ENTER: &str = "Enter";
const SPACE: &str = " ";
const TAB: &str = "Tab";
const IN_TAB_ORDER: i32 = 0;
const OUT_OF_TAB_ORDER: i32 = -1;

/// The element a button is drawn as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonElement {
    /// A `<button>`, which the browser activates with Enter and Space.
    #[default]
    Native,
    /// An `<a>` with an `href`, which the browser follows on Enter.
    Link,
    /// Any other element, such as a `<span>`, which the part activates.
    Other,
}

/// The props of Base UI's `Button` that change how it behaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonState {
    /// Whether the button ignores the user.
    pub disabled: bool,
    /// Whether a disabled button stays in the tab order, announced as
    /// disabled.
    pub focusable_when_disabled: bool,
}

/// The attributes Base UI gives the element, before the caller's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonAttributes {
    /// `type`: `button`, on a `<button>` only.
    pub button_type: Option<&'static str>,
    /// `role`: `button`, on any other element.
    pub role: Option<&'static str>,
    /// `tabindex`: 0, or -1 for another element while it is disabled and
    /// not focusable.
    pub tab_index: i32,
    /// The `disabled` attribute of a `<button>` that is not focusable.
    pub disabled: bool,
    /// `aria-disabled`: on a `<button>` that stays focusable, and on any
    /// other element while disabled.
    pub aria_disabled: Option<bool>,
    /// `data-disabled`, present while disabled.
    pub data_disabled: bool,
}

/// The attributes of a button drawn as `element`.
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

/// The pointer and mouse events Base UI watches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressEvent {
    /// `click`.
    Click,
    /// `pointerdown`.
    PointerDown,
    /// `mousedown`.
    MouseDown,
}

/// What the part does with a press, before the caller's handler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressResponse {
    /// Calls `preventDefault`, so a disabled link is not followed and a
    /// disabled button sends no form.
    pub prevent_default: bool,
    /// Runs the caller's handler for the event.
    pub calls_handler: bool,
}

/// What the part does with a press: while disabled, the caller's handler is
/// skipped, and a click or a pointer press loses its default action.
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

/// Whether the caller's `keydown` and `keyup` handlers run: Base UI skips
/// them while disabled.
pub fn calls_key_handlers(state: ButtonState) -> bool {
    !state.disabled
}

/// A key event, as the part reads it once the caller's handler has run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent<'a> {
    /// The event's `key`: `Enter`, `" "` for Space, `Tab` and so on.
    pub key: &'a str,
    /// Whether the event started on the button itself, not inside it.
    pub on_element: bool,
    /// Whether a handler already called `preventDefault`.
    pub default_prevented: bool,
}

/// What the part does after a key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyResponse {
    /// Calls `preventDefault` on the event.
    pub prevent_default: bool,
    /// Dispatches a click on the button, with the modifier keys of the
    /// event.
    pub click: bool,
}

/// What the part does with a `keydown`.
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

/// A disabled button that stays focusable lets Tab move the focus on, and
/// stops every other key.
fn disabled_key_down(state: ButtonState, event: KeyEvent) -> KeyResponse {
    let is_tab = event.key == TAB;
    let stops_key = state.focusable_when_disabled && !is_tab;
    KeyResponse {
        prevent_default: stops_key,
        click: false,
    }
}

/// The browser follows a link on Enter. Space would scroll the page: the
/// part stops that and clicks when the key is released.
fn link_key_down(event: KeyEvent) -> KeyResponse {
    let is_space = event.key == SPACE;
    let stops_scroll = event.on_element && is_space;
    KeyResponse {
        prevent_default: stops_scroll,
        click: false,
    }
}

/// Another element clicks on Enter at once, and on Space when the key is
/// released, unless a handler prevented the key.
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

/// What the part does with a `keyup`: an element other than a `<button>`
/// clicks when Space is released on it.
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

/// The props of a button inside a composite, such as a toggle in a toggle
/// group or a tab in a tab list, that change how it behaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositeButtonState {
    /// Whether the button ignores the user.
    pub disabled: bool,
    /// Base UI's `focusableWhenDisabled`: left out, as a toggle leaves it,
    /// or given, as a tab gives it `true`. Left out, a disabled item is
    /// announced as disabled and the `<button>` is disabled too.
    pub focusable_when_disabled: Option<bool>,
}

impl CompositeButtonState {
    /// The state the rules of a button on its own read for presses and for
    /// the caller's key handlers, which only look at `disabled`.
    pub fn button_state(self) -> ButtonState {
        let focusable = self.focusable_when_disabled.unwrap_or(false);
        ButtonState {
            disabled: self.disabled,
            focusable_when_disabled: focusable,
        }
    }
}

/// The attributes Base UI gives a button inside a composite, before the
/// caller's own. The composite gives its `tabindex`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositeButtonAttributes {
    /// `type`: `button`, on a `<button>` only.
    pub button_type: Option<&'static str>,
    /// `role`: `button`, on any other element.
    pub role: Option<&'static str>,
    /// The `disabled` attribute of a `<button>`.
    pub disabled: bool,
    /// `aria-disabled`: always on a `<button>` that may keep the focus, and
    /// on any other element while disabled.
    pub aria_disabled: Option<bool>,
    /// `data-disabled`, present while disabled.
    pub data_disabled: bool,
}

/// The attributes of a button inside a composite, drawn as `element`.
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

/// A `<button>` that does not stay focusable when disabled takes the
/// `disabled` attribute.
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

/// What a button inside a composite does with a `keydown`. Space clicks it
/// at once, as Base UI's composite items do, unless the item's role reads
/// text as it is typed (`navigates_text`, a menu item or an option) and a
/// handler prevented the key, as typeahead does. Enter clicks an element
/// other than a `<button>` or a link; a `<button>` and a link leave Enter to
/// the browser.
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

/// Space on a composite item clicks it, unless typeahead took the key.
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

/// What a button inside a composite does with a `keyup`: a `<button>` stops
/// the click the browser makes when Space is released, since the press
/// already clicked it.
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
