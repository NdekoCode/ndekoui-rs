//! The parts around a combobox's input: the input, its group, the trigger,
//! the icon and the clear button.

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::event::on;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::combobox::chip_from_input;
use ndekoui_core::field::FieldState;
use ndekoui_core::popup::{OpenChangeReason, open_attribute};
use web_sys::{CompositionEvent, Element, Event, HtmlElement, HtmlInputElement, InputEvent};

use super::popup::Placement;
use super::{Combobox, ComboboxContext, ElementSignal, TRUE, use_combobox};
use crate::button::{Button, presence};
use crate::id::use_id;
use crate::labelable::Labelable;
use crate::motion::{TransitionPresence, use_transition_status};

const COMBOBOX: &str = "combobox";
const LISTBOX: &str = "listbox";
const DIALOG: &str = "dialog";
const GROUP: &str = "group";
const BUTTON: &str = "button";
const OFF: &str = "off";
const AUTOCORRECT: &str = "autocorrect";
const NONE: &str = "none";
const LIST: &str = "list";
const FALSE: &str = "false";
const DISMISS: &str = "Dismiss";
const TOUCH: &str = "touch";
const INSERT_REPLACEMENT_TEXT: &str = "insertReplacementText";
/// What Base UI's `isInteractiveElement` treats as a control of its own,
/// which a press on the input's group leaves alone.
const INTERACTIVE: &str = "button,a[href],[role=\"button\"],select,[tabindex]:not([tabindex=\"-1\"]),input:not([type=\"hidden\"]):not([disabled]),[contenteditable]:not([contenteditable=\"false\"]),textarea:not([disabled])";
/// Base UI's `visuallyHidden`, for the dismiss button screen readers reach.
const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:fixed;top:0;left:0";

/// The field's state on a part outside the popup; a part inside the popup
/// shows none, as Base UI's `DEFAULT_FIELD_STATE_ATTRIBUTES`.
fn field_state_of(combobox: Combobox, inside_popup: bool) -> Option<FieldState> {
    if inside_popup {
        return None;
    }
    let field = combobox.field?;
    Some(field.state())
}

/// The attributes the parts around the input share, as Base UI's
/// `triggerStateAttributesMapping`.
#[derive(Clone, Copy)]
struct PartState {
    combobox: Combobox,
    inside_popup: bool,
}

impl PartState {
    fn field(self) -> Option<FieldState> {
        field_state_of(self.combobox, self.inside_popup)
    }

    fn popup_open(self) -> Option<&'static str> {
        let is_open = self.combobox.open.get();
        open_attribute(is_open)
    }

    fn popup_side(self) -> Option<&'static str> {
        let is_mounted = self.combobox.is_mounted();
        let side = self.combobox.side.get();
        side.filter(|_| is_mounted)
    }

    fn list_empty(self) -> Option<&'static str> {
        let is_empty = self.combobox.is_list_empty();
        presence(is_empty)
    }

    fn disabled(self) -> Option<&'static str> {
        let is_disabled = self.combobox.disabled.get();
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
        let state = self.field()?;
        let is_disabled = self.combobox.disabled.get();
        let is_invalid = state.valid == Some(false);
        let shows = is_invalid && !is_disabled;
        shows.then_some(TRUE)
    }
}

/// The input that filters the list, as Base UI's `Combobox.Input`. Outside
/// the popup it takes the root's id and the field's state; inside it, the
/// focus lands on it as the popup opens. Attributes given to it land on
/// its `<input>`.
#[component]
pub fn ComboboxInput(
    /// The input's id, inside the popup.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The input's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the input ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
) -> impl IntoView {
    let context = use_combobox();
    let combobox = context.combobox;
    let inside_popup = use_context::<Placement>().is_some();
    let made_id = use_id();
    let id = Signal::derive(move || {
        if inside_popup {
            let given = id.get();
            return given.unwrap_or_else(|| made_id.clone());
        }
        combobox.id.get()
    });
    let part = PartState {
        combobox,
        inside_popup,
    };
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let shared = combobox.disabled.get();
        own || shared
    });
    let labelable = Labelable::around();
    let labelled_by = move || labelable.and_then(Labelable::label_id);
    let expanded = move || {
        let is_open = combobox.open.get();
        is_open.to_string()
    };
    let controls = move || {
        let is_open = combobox.open.get();
        is_open.then(|| combobox.list_id())
    };
    let active_descendant = move || {
        let is_open = combobox.open.get();
        let active = combobox.active.get();
        let index = active.filter(|_| is_open)?;
        Some(combobox.item_id(index))
    };
    let autocomplete = move || {
        if combobox.read_only {
            return NONE;
        }
        LIST
    };
    let read_only = combobox.read_only.then_some(TRUE);
    let required = combobox.required.then_some(TRUE);
    let value = move || combobox.input_value.get();
    let composing = StoredValue::new(false);
    let node = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        let Some(input) = node.get() else {
            return;
        };
        let element: Element = input.into();
        combobox.input.set(Some(element));
        combobox.input_inside_popup.set(inside_popup);
        if inside_popup {
            combobox.set_input(String::new(), false);
        }
    });
    on_cleanup(move || {
        let _ = combobox.input.try_set(None);
    });
    let focus = move |_: ev::FocusEvent| {
        let Some(field) = field_of(combobox, inside_popup) else {
            return;
        };
        field.set_focused(true);
    };
    let blur = move |_: ev::FocusEvent| {
        let Some(field) = field_of(combobox, inside_popup) else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if !validates {
            return;
        }
        let values = combobox.values.get_untracked();
        field.commit(values.join(","));
    };
    let composition_start = move |_: CompositionEvent| {
        composing.set_value(true);
    };
    let composition_end = move |event: CompositionEvent| {
        composing.set_value(false);
        let text = target_value(event.as_ref());
        combobox.set_input(text, true);
    };
    let input = move |event: ev::Event| {
        let is_composing = composing.get_value();
        input_change(combobox, &event, is_composing, is_disabled.get_untracked());
    };
    let key_down = move |event: ev::KeyboardEvent| {
        let handled = input_key_down(context, &event, is_disabled.get_untracked());
        if handled {
            return;
        }
        context.navigation.trigger_key_down(&event);
    };
    let mouse_down = move |event: ev::MouseEvent| {
        let is_primary = event.button() == 0;
        let locked = is_disabled.get_untracked();
        let opens = is_primary && !locked;
        if !opens {
            return;
        }
        let as_event: &Event = event.as_ref();
        combobox.set_open(true, OpenChangeReason::None, Some(as_event.clone()), false);
    };
    let draws_dismiss = move || {
        let is_open = combobox.open.get();
        let manages_focus = !inside_popup || combobox.modal;
        let draws = is_open && manages_focus;
        draws.then(|| view! { <DismissButton combobox=combobox element=combobox.start_dismiss/> })
    };
    // Leptos holds at most 26 attributes on one element, counting the ones
    // a caller spreads on it, so the state attributes and the listeners go
    // in a group each.
    let state_attributes = move || {
        (
            custom_attribute("data-popup-open", move || part.popup_open()),
            custom_attribute("data-pressed", move || part.popup_open()),
            custom_attribute("data-disabled", move || part.disabled()),
            custom_attribute("data-readonly", move || part.read_only()),
            custom_attribute("data-popup-side", move || part.popup_side()),
            custom_attribute("data-list-empty", move || part.list_empty()),
            custom_attribute("data-touched", move || {
                part.field().and_then(FieldState::data_touched)
            }),
            custom_attribute("data-dirty", move || {
                part.field().and_then(FieldState::data_dirty)
            }),
            custom_attribute("data-valid", move || {
                part.field().and_then(FieldState::data_valid)
            }),
            custom_attribute("data-invalid", move || {
                part.field().and_then(FieldState::data_invalid)
            }),
            custom_attribute("data-filled", move || {
                part.field().and_then(FieldState::data_filled)
            }),
            custom_attribute("data-focused", move || {
                part.field().and_then(FieldState::data_focused)
            }),
        )
    };
    let events = move || {
        (
            on(ev::focus, focus),
            on(ev::blur, blur),
            on(ev::compositionstart, composition_start),
            on(ev::compositionend, composition_end),
            on(ev::input, input),
            on(ev::keydown, key_down),
            on(ev::mousedown, mouse_down),
        )
    };
    view! {
        {draws_dismiss}
        <AttributeInterceptor let:attrs>
            <input
                node_ref=node
                autocomplete=OFF
                spellcheck={FALSE}
                {..custom_attribute(AUTOCORRECT, OFF)}
                autocapitalize=NONE
                role=COMBOBOX
                aria-expanded=expanded
                aria-haspopup=LISTBOX
                aria-controls=controls
                aria-autocomplete=autocomplete
                aria-activedescendant=active_descendant
                aria-readonly=read_only
                aria-required=required
                aria-labelledby=labelled_by
                aria-invalid=move || part.aria_invalid()
                id=id
                disabled=move || is_disabled.get()
                readonly={combobox.read_only}
                {..attrs}
                class=move || class.get()
                prop:value=value
                value=combobox.input_value.get_untracked()
                {..state_attributes()}
                {..events()}
            />
        </AttributeInterceptor>
    }
}

/// The field a part outside the popup reports to.
fn field_of(combobox: Combobox, inside_popup: bool) -> Option<crate::field::FieldContext> {
    if inside_popup {
        return None;
    }
    combobox.field
}

/// The value of the input an event comes from.
fn target_value(event: &Event) -> String {
    let target = event.target();
    let input = target.and_then(|target| target.dyn_into::<HtmlInputElement>().ok());
    input.map(|input| input.value()).unwrap_or_default()
}

/// Typing in the input, as Base UI's `ComboboxInput` `onChange`: the text
/// filters the list, which opens on text the user typed.
fn input_change(combobox: Combobox, event: &Event, is_composing: bool, is_disabled: bool) {
    let text = target_value(event);
    let input_type = event
        .dyn_ref::<InputEvent>()
        .map(InputEvent::input_type)
        .unwrap_or_default();
    let is_autofill = input_type.is_empty() || input_type == INSERT_REPLACEMENT_TEXT;
    let opens_on_input = is_composing || !is_autofill;
    if !is_composing {
        combobox.set_input(text.clone(), opens_on_input);
    }
    let is_empty = text.is_empty();
    let inside_popup = combobox.input_inside_popup.get_untracked();
    let clears_single = is_empty && !inside_popup && !combobox.multiple;
    if clears_single && !is_composing {
        combobox.set_values(Vec::new());
    }
    let has_text = !text.trim().is_empty();
    let locked = combobox.read_only || is_disabled;
    let opens = has_text && opens_on_input && !locked;
    let was_open = combobox.open.get_untracked();
    if opens {
        combobox.set_open(true, OpenChangeReason::None, Some(event.clone()), true);
        combobox.highlight(None);
        return;
    }
    if was_open {
        combobox.highlight(None);
    }
}

/// A key in the input, as Base UI's `ComboboxInput` `onKeyDown`, before the
/// list navigation: returns whether the key is spent.
fn input_key_down(context: ComboboxContext, event: &ev::KeyboardEvent, is_disabled: bool) -> bool {
    let combobox = context.combobox;
    if has_any_modifier(event) {
        return false;
    }
    let key = event.key();
    let is_open = combobox.open.get_untracked();
    let locked = is_disabled || combobox.read_only;
    if locked {
        let has_active = combobox.active.get_untracked().is_some();
        let is_enter = key == "Enter";
        let picks_open = is_open && has_active;
        let holds_enter = is_enter && picks_open;
        let keeps_value = holds_enter && combobox.read_only;
        if keeps_value {
            event.prevent_default();
            event.stop_propagation();
        }
        return true;
    }
    let Some(input) = combobox.input_element() else {
        return false;
    };
    let is_home = key == "Home";
    let is_end = key == "End";
    if is_home || is_end {
        event.prevent_default();
        event.stop_propagation();
        let length = input.value().chars().count() as u32;
        let cursor = cursor_of(is_home, length);
        let _ = input.set_selection_range(cursor, cursor);
        return true;
    }
    let is_mounted = combobox.is_mounted();
    let is_escape = key == "Escape";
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
    let text = input.value();
    let has_chips = combobox.chips_container.get_untracked().is_some();
    let value_count = combobox.values.with_untracked(Vec::len);
    let is_backspace = key == "Backspace";
    let is_empty = text.is_empty();
    let has_values = value_count > 0;
    let erases = is_backspace && is_empty;
    let removes_last = has_chips && erases && has_values;
    if removes_last {
        let chip_count = combobox.chips.with_untracked(Vec::len);
        let drawn_last = chip_count.checked_sub(1);
        let index = drawn_last.unwrap_or(value_count - 1);
        combobox.highlight(None);
        combobox.remove_value_at(index);
        return true;
    }
    if has_chips {
        let selection = input.selection_start().ok().flatten();
        let caret = selection.unwrap_or(0) as usize;
        let chip_count = combobox.chips.with_untracked(Vec::len);
        let chip = chip_from_input(&key, caret, value_count, chip_count, false);
        if let Some(index) = chip {
            event.prevent_default();
            focus_chip(combobox, index);
        }
    }
    let is_enter = key == "Enter";
    let picks = is_enter && is_open;
    if !picks {
        return false;
    }
    let has_active = combobox.active.get_untracked().is_some();
    if !has_active {
        let as_event: &Event = event.as_ref();
        combobox.set_open(false, OpenChangeReason::None, Some(as_event.clone()), false);
        return true;
    }
    event.prevent_default();
    event.stop_propagation();
    combobox.press_active();
    true
}

/// Whether Ctrl, Shift, Alt or Meta is held.
fn has_any_modifier(event: &ev::KeyboardEvent) -> bool {
    let ctrl = event.ctrl_key();
    let shift = event.shift_key();
    let alt = event.alt_key();
    let meta = event.meta_key();
    ctrl || shift || alt || meta
}

/// Where Home or End puts the caret.
fn cursor_of(is_home: bool, length: u32) -> u32 {
    if is_home {
        return 0;
    }
    length
}

/// Moves the focus to the chip at `index`.
pub(super) fn focus_chip(combobox: Combobox, index: usize) {
    let chip = combobox.chips.with_untracked(|entries| {
        let entry = entries.get(index)?;
        Some(entry.element.clone())
    });
    let Some(chip) = chip else {
        return;
    };
    let Some(chip) = chip.dyn_ref::<HtmlElement>() else {
        return;
    };
    let _ = chip.focus();
}

/// The hidden button that closes the list for a screen reader, as Base
/// UI's `ComboboxInternalDismissButton`.
#[component]
pub(super) fn DismissButton(
    combobox: Combobox,
    /// Where the button's element goes, for the popup's focus manager.
    element: ElementSignal,
) -> impl IntoView {
    let click = move |event: ev::MouseEvent| {
        let as_event: &Event = event.as_ref();
        combobox.set_open(
            false,
            OpenChangeReason::ClosePress,
            Some(as_event.clone()),
            false,
        );
    };
    let node = SlotNode { element };
    on_cleanup(move || {
        let _ = element.try_set(None);
    });
    view! {
        <span
            node_ref=node
            role=BUTTON
            aria-label=DISMISS
            style=VISUALLY_HIDDEN
            on:click=click
        ></span>
    }
}

/// The clear button's node: the combobox's state and the button's
/// transition both follow it.
#[derive(Clone, Copy)]
struct ClearNode {
    element: ElementSignal,
    transition: TransitionPresence,
}

impl NodeRefContainer<leptos::html::Button> for ClearNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
        let node = self.transition.node();
        NodeRefContainer::<leptos::html::Button>::load(node, element);
    }
}

/// A part's node, which the combobox's state follows.
#[derive(Clone, Copy)]
pub(super) struct SlotNode {
    pub(super) element: ElementSignal,
}

impl<E: ElementType> NodeRefContainer<E> for SlotNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// A press on the input's group or chips area, as Base UI's
/// `handleInputPress`: the input takes the focus and the list opens,
/// unless the press lands on a control of its own.
pub(super) fn press_input_area(
    combobox: Combobox,
    event: &ev::MouseEvent,
    ignores: impl Fn(&Element) -> bool,
) {
    let target = event.target();
    let target = target.and_then(|target| target.dyn_into::<Element>().ok());
    let current = event.current_target();
    let current = current.and_then(|current| current.dyn_into::<Element>().ok());
    if let Some(target) = target.as_ref() {
        let is_self = current.as_ref() == Some(target);
        let is_control = is_interactive(target);
        let skips = ignores(target) || is_control;
        if !is_self && skips {
            return;
        }
    }
    event.prevent_default();
    let is_disabled = combobox.disabled.get_untracked();
    if is_disabled {
        return;
    }
    combobox.focus_input();
    let as_event: &Event = event.as_ref();
    combobox.set_open(true, OpenChangeReason::None, Some(as_event.clone()), false);
}

/// Whether `element` is a control of its own, as Base UI's
/// `isInteractiveElement`.
fn is_interactive(element: &Element) -> bool {
    let found = element.closest(INTERACTIVE);
    found.ok().flatten().is_some()
}
