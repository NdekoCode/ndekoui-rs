//! The parts around a combobox's input: the input, its group, the trigger,
//! the icon and the clear button, as Base UI's `Combobox.Input`,
//! `Combobox.InputGroup`, `Combobox.Trigger`, `Combobox.Icon` and
//! `Combobox.Clear`.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::combobox::chip_from_input;
use ndekoui_core::field::FieldState;
use ndekoui_core::popup::{OpenChangeReason, open_attribute};

use super::popup::{DismissButton, Placement};
use super::{Combobox, ComboboxContext, TRUE, key_interaction, pointer_interaction, use_combobox};
use crate::button::{Button, bool_text, presence};
use crate::field::control_state_of;
use crate::id::use_id;
use crate::labelable::Labelable;
use crate::motion::use_transition_status;

const COMBOBOX: &str = "combobox";
const LISTBOX: &str = "listbox";
const DIALOG: &str = "dialog";
const GROUP: &str = "group";
const OFF: &str = "off";
const NONE: &str = "none";
const LIST: &str = "list";
const FALSE: &str = "false";
const MOUSE: &str = "mouse";
const TOUCH: &str = "touch";
const ENTER: &str = "Enter";
const ESCAPE: &str = "Escape";
const BACKSPACE: &str = "Backspace";
const HOME: &str = "Home";
const END: &str = "End";
const ARROW_DOWN: &str = "ArrowDown";
const ARROW_UP: &str = "ArrowUp";

/// The `inputType` Firefox gives autofill.
#[cfg(target_arch = "wasm32")]
const INSERT_REPLACEMENT_TEXT: &str = "insertReplacementText";

/// Puts the caret of an input at its start or its end, which Home and End
/// do not do in a text input on every platform.
const MOVE_CARET: &str = r#"
const [id, atStart] = await dioxus.recv();
const input = document.getElementById(id);
if (input) {
  const place = atStart ? 0 : input.value.length;
  input.setSelectionRange(place, place);
}
"#;

/// Sends where the caret of an input stands.
const READ_CARET: &str = r#"
const id = await dioxus.recv();
const input = document.getElementById(id);
dioxus.send(input ? input.selectionStart ?? 0 : 0);
"#;

/// Gives the focus to a chip, by its place among the combobox's chips.
const FOCUS_CHIP: &str = r#"
const [prefix, index] = await dioxus.recv();
const chips = document.querySelectorAll(`[data-ndekoui-combobox-chip^="${prefix}"]`);
const chip = chips[index];
if (chip) {
  chip.focus();
}
"#;

/// The field's state that a part outside the popup draws.
fn field_state_of(combobox: Combobox, inside_popup: bool) -> Option<FieldState> {
    if inside_popup {
        return None;
    }
    let field = combobox.field?;
    let is_disabled = (combobox.disabled)();
    let state = control_state_of(Some(field), is_disabled);
    Some(state)
}

/// The state the parts around the input draw as attributes.
#[derive(Clone, Copy)]
struct PartState {
    combobox: Combobox,
    field: Option<FieldState>,
}

impl PartState {
    fn of(combobox: Combobox, inside_popup: bool) -> Self {
        Self {
            combobox,
            field: field_state_of(combobox, inside_popup),
        }
    }

    fn popup_open(self) -> Option<&'static str> {
        let is_open = self.combobox.is_open();
        open_attribute(is_open)
    }

    fn popup_side(self) -> Option<&'static str> {
        let is_mounted = self.combobox.is_mounted();
        let side = (self.combobox.side)();
        side.filter(|_| is_mounted)
    }

    fn list_empty(self) -> Option<&'static str> {
        let is_empty = self.combobox.is_list_empty();
        presence(is_empty)
    }

    fn disabled(self) -> Option<&'static str> {
        let is_disabled = (self.combobox.disabled)();
        presence(is_disabled)
    }

    fn read_only(self) -> Option<&'static str> {
        presence(self.combobox.read_only)
    }

    fn placeholder(self) -> Option<&'static str> {
        let has_value = self.combobox.has_value();
        presence(!has_value)
    }

    fn aria_invalid(self) -> Option<&'static str> {
        let state = self.field?;
        let is_disabled = (self.combobox.disabled)();
        let is_invalid = state.valid == Some(false);
        let shows = is_invalid && !is_disabled;
        shows.then_some(TRUE)
    }

    fn touched(self) -> Option<&'static str> {
        self.field.and_then(|state| state.data_touched())
    }

    fn dirty(self) -> Option<&'static str> {
        self.field.and_then(|state| state.data_dirty())
    }

    fn valid(self) -> Option<&'static str> {
        self.field.and_then(|state| state.data_valid())
    }

    fn invalid(self) -> Option<&'static str> {
        self.field.and_then(|state| state.data_invalid())
    }

    fn filled(self) -> Option<&'static str> {
        self.field.and_then(|state| state.data_filled())
    }

    fn focused(self) -> Option<&'static str> {
        self.field.and_then(|state| state.data_focused())
    }
}

/// The input, as Base UI's `Combobox.Input`: typing filters the list and
/// opens it, the arrow keys move its highlight, and Enter picks the
/// highlighted item.
#[component]
pub fn ComboboxInput(
    #[props(into)] id: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    /// Runs first on `keydown`. Returning `true` keeps the input's own
    /// handling of the key from running, as Base UI's
    /// `preventBaseUIHandler`.
    onkeydown: Option<Callback<KeyboardEvent, bool>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_combobox();
    let combobox = context.combobox;
    let inside_popup = try_use_context::<Placement>().is_some();
    let made_id = use_id();
    let root_id = (combobox.id)();
    let mut input_id = root_id;
    if inside_popup {
        input_id = id.unwrap_or(made_id);
    }
    let part = PartState::of(combobox, inside_popup);
    let from_root = (combobox.disabled)();
    let is_disabled = disabled || from_root;
    let labelable = Labelable::use_around();
    let labelled_by = labelable.and_then(Labelable::label_id);
    let is_open = combobox.is_open();
    let expanded = bool_text(is_open);
    let controls = is_open.then(|| combobox.list_id());
    let active = (combobox.active)();
    let shown_active = active.filter(|_| is_open);
    let active_descendant = shown_active.map(|index| combobox.item_id(index));
    let mut autocomplete = LIST;
    if combobox.read_only {
        autocomplete = NONE;
    }
    let read_only = combobox.read_only.then_some(TRUE);
    let required = combobox.required.then_some(TRUE);
    let value = (combobox.input_value)();
    let composing = use_hook(|| CopyValue::new(None::<String>));
    let mounted_id = input_id.clone();
    let mounted = move |_event: MountedEvent| {
        let mut held = combobox.input_id;
        held.set(Some(mounted_id.clone()));
        let mut inside = combobox.input_inside_popup;
        inside.set(inside_popup);
        if inside_popup {
            combobox.set_input(String::new(), false);
        }
    };
    use_drop(move || {
        let mut held = combobox.input_id;
        let _ = held.try_write().map(|mut id| *id = None);
    });
    let focus = move |_event: FocusEvent| {
        let Some(field) = field_of(combobox, inside_popup) else {
            return;
        };
        field.set_focused(true);
    };
    let blur = move |_event: FocusEvent| {
        let Some(field) = field_of(combobox, inside_popup) else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if !validates {
            return;
        }
        let values = combobox.values.peek().clone();
        field.commit(values.join(","));
    };
    let composition_start = move |_event: CompositionEvent| {
        let mut held = composing;
        let text = combobox.input_value.peek().clone();
        held.set(Some(text));
    };
    let composition_end = move |_event: CompositionEvent| {
        let mut held = composing;
        let text = held.cloned();
        held.set(None);
        let Some(text) = text else {
            return;
        };
        input_change(combobox, text, is_disabled, true);
    };
    let input = move |event: FormEvent| {
        let text = event.value();
        let mut held = composing;
        let is_composing = held.peek().is_some();
        if is_composing {
            held.set(Some(text));
            return;
        }
        let is_typed = is_typed_input(&event);
        input_change(combobox, text, is_disabled, is_typed);
    };
    let key_down = move |event: KeyboardEvent| {
        if let Some(onkeydown) = onkeydown {
            let prevents_base = onkeydown.call(event.clone());
            if prevents_base {
                return;
            }
        }
        let handled = input_key_down(context, &event, is_disabled);
        if handled {
            return;
        }
        context.navigation.trigger_key_down(&event);
    };
    let mouse_down = move |event: MouseEvent| {
        event.stop_propagation();
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        let opens = is_primary && !is_disabled;
        if !opens {
            return;
        }
        combobox.set_open(
            true,
            OpenChangeReason::None,
            pointer_interaction(MOUSE),
            false,
        );
    };
    let manages_focus = !inside_popup || combobox.modal;
    let draws_dismiss = is_open && manages_focus;
    let start_dismiss_id = combobox.start_dismiss_id.cloned();
    rsx! {
        if draws_dismiss {
            DismissButton { id: start_dismiss_id }
        }
        input {
            autocomplete: OFF,
            spellcheck: FALSE,
            autocorrect: OFF,
            autocapitalize: NONE,
            role: COMBOBOX,
            "aria-expanded": expanded,
            "aria-haspopup": LISTBOX,
            "aria-controls": controls,
            "aria-autocomplete": autocomplete,
            "aria-activedescendant": active_descendant,
            "aria-readonly": read_only,
            "aria-required": required,
            "aria-labelledby": labelled_by,
            "aria-invalid": part.aria_invalid(),
            id: input_id,
            disabled: is_disabled,
            readonly: combobox.read_only,
            class,
            value,
            "data-popup-open": part.popup_open(),
            "data-pressed": part.popup_open(),
            "data-disabled": part.disabled(),
            "data-readonly": part.read_only(),
            "data-popup-side": part.popup_side(),
            "data-list-empty": part.list_empty(),
            "data-touched": part.touched(),
            "data-dirty": part.dirty(),
            "data-valid": part.valid(),
            "data-invalid": part.invalid(),
            "data-filled": part.filled(),
            "data-focused": part.focused(),
            "data-ndekoui-anchor": anchor_mark_of(combobox, inside_popup),
            onmounted: mounted,
            onfocus: focus,
            onblur: blur,
            oncompositionstart: composition_start,
            oncompositionend: composition_end,
            oninput: input,
            onkeydown: key_down,
            onmousedown: mouse_down,
            ..attributes,
        }
    }
}

/// The input outside a group anchors the popup.
fn anchor_mark_of(combobox: Combobox, inside_popup: bool) -> Option<String> {
    let has_group = (combobox.group_id)().is_some();
    let anchors = !inside_popup && !has_group;
    if !anchors {
        return None;
    }
    combobox.anchor.mark()
}

fn field_of(combobox: Combobox, inside_popup: bool) -> Option<crate::field::FieldContext> {
    if inside_popup {
        return None;
    }
    combobox.field
}

/// The text of the input changed: it filters the list and opens it.
/// Whether the text came from typing rather than from autofill, as Base
/// UI's `ComboboxInput` reads `inputType`: autofill sends none (Chrome) or
/// `insertReplacementText` (Firefox), and the list then stays closed.
#[cfg(target_arch = "wasm32")]
fn is_typed_input(event: &FormEvent) -> bool {
    let Some(native) = event.downcast::<web_sys::Event>() else {
        return true;
    };
    let key = js_sys::JsString::from("inputType");
    let value = js_sys::Reflect::get(native.as_ref(), key.as_ref());
    let input_type = value.ok().and_then(|value| value.as_string());
    let input_type = input_type.unwrap_or_default();
    let is_empty = input_type.is_empty();
    let is_replacement = input_type == INSERT_REPLACEMENT_TEXT;
    let is_autofill = is_empty || is_replacement;
    !is_autofill
}

/// Off the page every input counts as typed.
#[cfg(not(target_arch = "wasm32"))]
fn is_typed_input(_event: &FormEvent) -> bool {
    true
}

fn input_change(combobox: Combobox, text: String, is_disabled: bool, opens_on_input: bool) {
    combobox.set_input(text.clone(), opens_on_input);
    let is_empty = text.is_empty();
    let inside_popup = *combobox.input_inside_popup.peek();
    let clears_single = is_empty && !inside_popup && !combobox.multiple;
    if clears_single {
        combobox.set_values(Vec::new());
    }
    let has_text = !text.trim().is_empty();
    let locked = combobox.read_only || is_disabled;
    let opens = has_text && opens_on_input && !locked;
    let was_open = combobox.is_open_now();
    if opens {
        combobox.set_open(true, OpenChangeReason::None, key_interaction(), true);
        combobox.highlight(None);
        return;
    }
    if was_open {
        combobox.highlight(None);
    }
}

/// The input's own keys, before the list's: whether the key is taken.
fn input_key_down(context: ComboboxContext, event: &KeyboardEvent, is_disabled: bool) -> bool {
    let combobox = context.combobox;
    if has_any_modifier(event) {
        return false;
    }
    let key = event.key().to_string();
    let is_open = combobox.is_open_now();
    let locked = is_disabled || combobox.read_only;
    if locked {
        let has_active = combobox.active.peek().is_some();
        let is_enter = key == ENTER;
        let picks_open = is_open && has_active;
        let holds_enter = is_enter && picks_open;
        let keeps_value = holds_enter && combobox.read_only;
        if keeps_value {
            event.prevent_default();
            event.stop_propagation();
        }
        return true;
    }
    let input_id = combobox.input_id.peek().clone();
    let Some(input_id) = input_id else {
        return false;
    };
    let is_home = key == HOME;
    let is_end = key == END;
    if is_home || is_end {
        event.prevent_default();
        event.stop_propagation();
        let script = document::eval(MOVE_CARET);
        let _ = script.send((input_id, is_home));
        // An input in the popup lets the list take the key as well.
        let inside_popup = *combobox.input_inside_popup.peek();
        return !inside_popup;
    }
    let is_mounted = combobox.is_mounted();
    let is_escape = key == ESCAPE;
    let clears = is_escape && !is_mounted;
    if clears {
        let was_clear = !combobox.has_value();
        combobox.set_input(String::new(), false);
        combobox.set_values(Vec::new());
        if !was_clear {
            event.stop_propagation();
        }
        return true;
    }
    let text = combobox.input_value.peek().clone();
    let has_chips = combobox.chips_id.peek().is_some();
    let value_count = combobox.values.peek().len();
    let is_backspace = key == BACKSPACE;
    let is_empty = text.is_empty();
    let has_values = value_count > 0;
    let erases = is_backspace && is_empty;
    let removes_last = has_chips && erases && has_values;
    if removes_last {
        let chip_count = combobox.chips.peek().len();
        let drawn_last = chip_count.checked_sub(1);
        let index = drawn_last.unwrap_or(value_count - 1);
        combobox.highlight(None);
        combobox.remove_value_at(index);
        return true;
    }
    if has_chips {
        focus_chip_from_input(combobox, key.clone(), input_id);
    }
    let is_enter = key == ENTER;
    let picks = is_enter && is_open;
    if !picks {
        return false;
    }
    let has_active = combobox.active.peek().is_some();
    if !has_active {
        combobox.set_open(false, OpenChangeReason::None, key_interaction(), false);
        return true;
    }
    event.prevent_default();
    event.stop_propagation();
    combobox.press_active();
    true
}

/// The key that steps back from the caret at the input's start reaches
/// the last chip. The caret is read from the page, so the chip takes the
/// focus once it is known; the key moves no caret there.
fn focus_chip_from_input(combobox: Combobox, key: String, input_id: String) {
    let value_count = combobox.values.peek().len();
    let chip_count = combobox.chips.peek().len();
    let could_reach = chip_from_input(&key, 0, value_count, chip_count, false);
    if could_reach.is_none() {
        return;
    }
    spawn(async move {
        let mut script = document::eval(READ_CARET);
        let _ = script.send(input_id);
        let caret = script.recv::<usize>().await;
        let Ok(caret) = caret else {
            return;
        };
        let chip = chip_from_input(&key, caret, value_count, chip_count, false);
        let Some(index) = chip else {
            return;
        };
        focus_chip(combobox, index);
    });
}

fn has_any_modifier(event: &KeyboardEvent) -> bool {
    let held = event.modifiers();
    let ctrl = held.ctrl();
    let shift = held.shift();
    let alt = held.alt();
    let meta = held.meta();
    ctrl || shift || alt || meta
}

/// The mark the chips of a combobox start with.
pub(super) fn chip_prefix(combobox: Combobox) -> String {
    format!("{}-", combobox.number)
}

/// Gives the focus to the chip at `index`.
pub(super) fn focus_chip(combobox: Combobox, index: usize) {
    let prefix = chip_prefix(combobox);
    let script = document::eval(FOCUS_CHIP);
    let _ = script.send((prefix, index));
}

/// A press on the area around the input gives the input the focus and
/// opens the list. The input, the buttons and the chips inside the area
/// stop their own presses from reaching it.
pub(super) fn press_input_area(combobox: Combobox, event: &MouseEvent) {
    event.prevent_default();
    let is_disabled = *combobox.disabled.peek();
    if is_disabled {
        return;
    }
    combobox.focus_input();
    combobox.set_open(
        true,
        OpenChangeReason::None,
        pointer_interaction(MOUSE),
        false,
    );
}

/// The group around the input and its buttons, as Base UI's
/// `Combobox.InputGroup`: the popup is placed against it, and a press on
/// it reaches the input.
#[component]
pub fn ComboboxInputGroup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let part = PartState::of(combobox, false);
    let made_id = use_id();
    let mut in_page = use_signal(|| false);
    let anchor = combobox.anchor;
    let mounted_id = made_id.clone();
    let mounted = move |event: MountedEvent| {
        anchor.on_mounted(event);
        in_page.set(true);
        let mut held = combobox.group_id;
        held.set(Some(mounted_id.clone()));
    };
    use_drop(move || {
        let mut held = combobox.group_id;
        let _ = held.try_write().map(|mut id| *id = None);
    });
    let id = in_page().then_some(made_id);
    let mouse_down = move |event: MouseEvent| press_input_area(combobox, &event);
    rsx! {
        div {
            id,
            role: GROUP,
            class,
            "data-popup-open": part.popup_open(),
            "data-pressed": part.popup_open(),
            "data-disabled": part.disabled(),
            "data-readonly": part.read_only(),
            "data-popup-side": part.popup_side(),
            "data-list-empty": part.list_empty(),
            "data-placeholder": part.placeholder(),
            "data-touched": part.touched(),
            "data-dirty": part.dirty(),
            "data-valid": part.valid(),
            "data-invalid": part.invalid(),
            "data-filled": part.filled(),
            "data-focused": part.focused(),
            "data-ndekoui-anchor": anchor.mark(),
            onmounted: mounted,
            onmousedown: mouse_down,
            ..attributes,
            {children}
        }
    }
}

/// The button that opens the list, as Base UI's `Combobox.Trigger`: next
/// to the input, or drawn like a select's trigger when the input is
/// inside the popup.
#[component]
pub fn ComboboxTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let from_root = (combobox.disabled)();
    let is_disabled = disabled || from_root;
    let inside_popup = (combobox.input_inside_popup)();
    let root_id = (combobox.id)();
    let id = inside_popup.then_some(root_id);
    let tab_index = tab_index_of(inside_popup);
    let role = inside_popup.then(|| COMBOBOX.to_string());
    let is_open = combobox.is_open();
    let expanded = bool_text(is_open);
    let has_popup = popup_role_of(inside_popup);
    let mut controls = None;
    if is_open {
        controls = Some(controls_of(combobox, inside_popup));
    }
    let shows_required = inside_popup && combobox.required;
    let required = shows_required.then_some(TRUE);
    let shows_read_only = inside_popup && combobox.read_only;
    let read_only = shows_read_only.then_some(TRUE);
    let labelable = Labelable::use_around();
    let labelled_by = labelable.and_then(Labelable::label_id);
    let part = PartState::of(combobox, false);
    let pointer_type = use_hook(|| CopyValue::new(String::new()));
    let anchor = combobox.anchor;
    let mounted_id = id.clone();
    let mounted = move |event: MountedEvent| {
        if inside_popup {
            anchor.on_mounted(event);
        }
        let mut held = combobox.trigger_id;
        held.set(mounted_id.clone());
    };
    use_drop(move || {
        let mut held = combobox.trigger_id;
        let _ = held.try_write().map(|mut id| *id = None);
    });
    let anchor_mark = inside_popup.then(|| anchor.mark()).flatten();
    // Whether a pointer press precedes the next `click`, as Floating UI's
    // `useClick` with its `mousedown` event: the press opens on
    // `mousedown`, so only a click without one, from Enter or Space, opens.
    let press_pointer = use_hook(|| CopyValue::new(false));
    let pointer_down = move |event: PointerEvent| {
        let mut held = pointer_type;
        held.set(event.pointer_type());
        let mut pressed = press_pointer;
        pressed.set(true);
    };
    let click = move |_event: MouseEvent| {
        let mut pressed = press_pointer;
        let follows_press = pressed.cloned();
        if follows_press {
            pressed.set(false);
            return;
        }
        if is_disabled {
            return;
        }
        let is_open = combobox.is_open_now();
        combobox.set_open(
            !is_open,
            OpenChangeReason::TriggerPress,
            key_interaction(),
            false,
        );
    };
    let mouse_down = move |event: MouseEvent| {
        event.stop_propagation();
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if is_disabled || !is_primary {
            return;
        }
        let pointer = pointer_type.cloned();
        let is_touch = pointer == TOUCH;
        if !is_touch {
            combobox.focus_input();
            if !inside_popup {
                event.prevent_default();
            }
        }
        let is_open = combobox.is_open_now();
        combobox.set_open(
            !is_open,
            OpenChangeReason::TriggerPress,
            pointer_interaction(&pointer),
            false,
        );
    };
    let key_down = move |event: KeyboardEvent| {
        let mut pressed = press_pointer;
        pressed.set(false);
        let key = event.key().to_string();
        let is_down = key == ARROW_DOWN;
        let is_up = key == ARROW_UP;
        let is_arrow = is_down || is_up;
        if !is_arrow {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        combobox.set_open(
            true,
            OpenChangeReason::ListNavigation,
            key_interaction(),
            false,
        );
        combobox.focus_input();
    };
    let focus = move |_event: FocusEvent| {
        let Some(field) = combobox.field else {
            return;
        };
        field.set_focused(true);
    };
    let blur = move |_event: FocusEvent| {
        let is_open = combobox.is_open_now();
        if is_open {
            return;
        }
        combobox.blur_field();
    };
    rsx! {
        Button {
            class,
            disabled: is_disabled,
            tabindex: tab_index,
            role,
            onpointerdown: pointer_down,
            onmousedown: mouse_down,
            onclick: click,
            onkeydown: key_down,
            onfocus: focus,
            onblur: blur,
            onmounted: mounted,
            id,
            "aria-expanded": expanded,
            "aria-haspopup": has_popup,
            "aria-controls": controls,
            "aria-required": required,
            "aria-readonly": read_only,
            "aria-labelledby": labelled_by,
            "aria-invalid": part.aria_invalid(),
            "data-popup-open": part.popup_open(),
            "data-pressed": part.popup_open(),
            "data-readonly": part.read_only(),
            "data-popup-side": part.popup_side(),
            "data-list-empty": part.list_empty(),
            "data-placeholder": part.placeholder(),
            "data-touched": part.touched(),
            "data-dirty": part.dirty(),
            "data-valid": part.valid(),
            "data-invalid": part.invalid(),
            "data-filled": part.filled(),
            "data-focused": part.focused(),
            "data-ndekoui-anchor": anchor_mark,
            attributes,
            {children}
        }
    }
}

fn controls_of(combobox: Combobox, inside_popup: bool) -> String {
    if inside_popup {
        return combobox.popup_id();
    }
    combobox.list_id()
}

fn tab_index_of(inside_popup: bool) -> i32 {
    if inside_popup {
        return 0;
    }
    -1
}

fn popup_role_of(inside_popup: bool) -> &'static str {
    if inside_popup {
        return DIALOG;
    }
    LISTBOX
}

/// The trigger's icon, as Base UI's `Combobox.Icon`.
#[component]
pub fn ComboboxIcon(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        span { "aria-hidden": TRUE, class, ..attributes, {children} }
    }
}

/// The button that empties the input and the values, as Base UI's
/// `Combobox.Clear`: in the page while a value is chosen.
#[component]
pub fn ComboboxClear(
    #[props(into)] class: Option<String>,
    #[props(default)] keep_mounted: bool,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let is_visible = combobox.has_value();
    let transition = use_transition_status(is_visible);
    let from_root = (combobox.disabled)();
    let is_disabled = disabled || from_root;
    let is_mounted = transition.is_mounted();
    let shows = keep_mounted || is_mounted;
    if !shows {
        return rsx! {};
    }
    let is_open = combobox.is_open();
    let mouse_down = move |event: MouseEvent| {
        event.stop_propagation();
        event.prevent_default();
    };
    let click = move |_event: MouseEvent| {
        if combobox.read_only {
            return;
        }
        combobox.clear_all();
        combobox.focus_input();
    };
    let mounted = move |_event: MountedEvent| transition.on_mounted();
    rsx! {
        Button {
            class,
            disabled: is_disabled,
            tabindex: -1,
            onmousedown: mouse_down,
            onclick: click,
            onmounted: mounted,
            "data-visible": presence(is_visible),
            "data-popup-open": presence(is_open),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            attributes,
            {children}
        }
    }
}
