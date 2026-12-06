//! The button that opens a select and shows its value, as Base UI's
//! `Select.Trigger`, `Select.Value` and `Select.Icon`.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, PressEvent, button_attributes, key_down, press,
};
use ndekoui_core::field::FieldState;
use ndekoui_core::menu::{PressRelease, TriggerPress, press_opens, release_cancels_open};
use ndekoui_core::popup::{OpenChangeReason, open_attribute};
use ndekoui_core::select::{has_selected_value, selected_label};

use super::{EventFacts, SelectContext, use_select};
use crate::button::{bool_text, handle_key, presence};
use crate::field::control_state_of;
use crate::labelable::{Labelable, use_labelable_id};
use crate::list_navigation::is_virtual_pointer;
use crate::menu::{
    NEXT_FRAME, ReleaseFacts, VIRTUAL, WATCH_RELEASE, interaction_of, is_mouse_like, is_press,
    is_press_or_key, virtual_or,
};
use crate::time::{now_ms, wait_ms};

const COMBOBOX: &str = "combobox";
const LISTBOX: &str = "listbox";
const TRUE: &str = "true";
const CLICK: &str = "click";
const MOUSE_DOWN: &str = "mousedown";
const MOUSE: &str = "mouse";
const FOCUSABLE: i32 = 0;
const UNFOCUSABLE: i32 = -1;

/// What the trigger keeps between the events of a press.
#[derive(Clone, Copy)]
struct Trigger {
    context: SelectContext,
    /// The pointer type of the press under way, which the `mousedown`
    /// handled, so its `click` does nothing more.
    press_pointer: CopyValue<Option<String>>,
    /// The pointer type of the last `pointerdown`, empty after a key, which
    /// a click reports.
    last_pointer: CopyValue<String>,
    /// Counts the frames a press waits for, so a later press drops the
    /// earlier one.
    frame: CopyValue<u64>,
}

/// The button that opens the list and shows the value, as Base UI's
/// `Select.Trigger`: a press opens the list on the selected item, the
/// arrow keys open it too, and typed characters pick the matching item
/// while it is closed. Other attributes reach the `<button>`.
#[component]
pub fn SelectTrigger(
    /// The button's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the trigger ignores the user.
    #[props(default)]
    disabled: bool,
    /// The button's id, as Base UI's `id`: the select's own id when none.
    #[props(into)]
    id: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_select();
    let select = context.select;
    // A field's label points at the trigger's own id, as Base UI's
    // `useLabelableId` in `SelectTrigger`.
    use_labelable_id(id.clone());
    let trigger = use_hook(|| Trigger {
        context,
        press_pointer: CopyValue::new(None),
        last_pointer: CopyValue::new(String::new()),
        frame: CopyValue::new(0),
    });
    let labelable = Labelable::use_around();
    let from_root = (select.disabled)();
    let is_disabled = disabled || from_root;
    let state = ButtonState {
        disabled: is_disabled,
        focusable_when_disabled: false,
    };
    let base = button_attributes(ButtonElement::Native, state);
    let tab_index = tab_index_of(is_disabled);
    let is_open = select.is_open();
    let expanded = bool_text(is_open);
    let controls = is_open.then(|| select.list_id());
    let labelled_by = labelable.and_then(Labelable::label_id);
    let read_only = select.read_only.then_some(TRUE);
    let required = select.required.then_some(TRUE);
    let popup_open = open_attribute(is_open);
    let value = (select.value)();
    let has_value = has_selected_value(value.as_deref());
    let is_mounted = select.transition.is_mounted();
    let side = (select.side)();
    let popup_side = side.filter(|_| is_mounted);
    let field_state = control_state_of(select.field, is_disabled);
    let has_field = select.field.is_some();
    let field_state = has_field.then_some(field_state);
    let aria_invalid = field_state.filter(is_invalid_state).map(|_| TRUE);
    let id = id.unwrap_or_else(|| (select.id)());
    let anchor = select.anchor;
    let shown_id = id.clone();
    let mounted = move |event: MountedEvent| {
        anchor.on_mounted(event);
        let mut shown_trigger_id = select.shown_trigger_id;
        shown_trigger_id.set(Some(shown_id.clone()));
    };
    use_drop(move || {
        let mut shown_trigger_id = select.shown_trigger_id;
        let _ = shown_trigger_id.try_write().map(|mut held| *held = None);
    });
    let pointer_down = move |event: PointerEvent| {
        let response = press(state, PressEvent::PointerDown);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.pointer_down(&event);
    };
    let release_id = id.clone();
    let mouse_down = move |event: MouseEvent| {
        let response = press(state, PressEvent::MouseDown);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.mouse_down(&event, &release_id);
    };
    let click = move |event: MouseEvent| {
        let response = press(state, PressEvent::Click);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.click();
    };
    let key_down_handler = move |event: KeyboardEvent| {
        if !is_disabled {
            trigger.key_down(&event);
        }
        handle_key(ButtonElement::Native, state, event, None, key_down);
    };
    let key_up_handler = move |event: KeyboardEvent| {
        handle_key(
            ButtonElement::Native,
            state,
            event,
            None,
            ndekoui_core::button::key_up,
        );
    };
    let focus = move |_event: FocusEvent| trigger.focus(is_disabled);
    let blur = move |_event: FocusEvent| trigger.blur();
    let pointer_enter = move |event: PointerEvent| {
        let is_virtual = is_virtual_pointer(&event);
        context.navigation.trigger_pointer(is_virtual);
    };
    let focus_in = move |_event: FocusEvent| context.typeahead.focus_in();
    let focus_out = move |_event: FocusEvent| context.typeahead.focus_out();
    rsx! {
        button {
            r#type: base.button_type,
            disabled: base.disabled,
            tabindex: tab_index,
            id,
            role: COMBOBOX,
            "aria-expanded": expanded,
            "aria-haspopup": LISTBOX,
            "aria-controls": controls,
            "aria-labelledby": labelled_by,
            "aria-readonly": read_only,
            "aria-required": required,
            "aria-invalid": aria_invalid,
            "data-popup-open": popup_open,
            "data-pressed": popup_open,
            "data-disabled": presence(is_disabled),
            "data-readonly": presence(select.read_only),
            "data-popup-side": popup_side,
            "data-placeholder": presence(!has_value),
            "data-touched": field_state.and_then(|state| state.data_touched()),
            "data-dirty": field_state.and_then(|state| state.data_dirty()),
            "data-valid": field_state.and_then(|state| state.data_valid()),
            "data-invalid": field_state.and_then(|state| state.data_invalid()),
            "data-filled": field_state.and_then(|state| state.data_filled()),
            "data-focused": field_state.and_then(|state| state.data_focused()),
            "data-ndekoui-anchor": anchor.mark(),
            class,
            onmounted: mounted,
            onpointerdown: pointer_down,
            onmousedown: mouse_down,
            onclick: click,
            onkeydown: key_down_handler,
            onkeyup: key_up_handler,
            onfocus: focus,
            onblur: blur,
            onpointerenter: pointer_enter,
            onfocusin: focus_in,
            onfocusout: focus_out,
            ..attributes,
            {children}
        }
    }
}

fn tab_index_of(is_disabled: bool) -> i32 {
    if is_disabled {
        return UNFOCUSABLE;
    }
    FOCUSABLE
}

/// Whether the field shows the control as invalid.
fn is_invalid_state(state: &FieldState) -> bool {
    state.valid == Some(false)
}

impl Trigger {
    /// A `mousedown`: a release away from the trigger and the list cancels
    /// the open, then the press opens or closes the list in the next
    /// frame, as Floating UI's `useClick` with its `mousedown` event.
    fn mouse_down(self, event: &MouseEvent, trigger_id: &str) {
        self.arm_release(trigger_id);
        self.context.navigation.trigger_click(false);
        self.press_down(event);
    }

    /// A click a `mousedown` did not handle, from a key or a screen
    /// reader, toggles the list.
    fn click(self) {
        let pointer = self.last_pointer.cloned();
        self.note_open_method(&pointer);
        let is_virtual = pointer.is_empty();
        self.context.navigation.trigger_click(is_virtual);
        let mut press_pointer = self.press_pointer;
        let follows_press = press_pointer.peek().is_some();
        if follows_press {
            press_pointer.set(None);
            return;
        }
        let next_open = self.next_open(is_press_or_key);
        let facts = EventFacts::click(CLICK, &pointer);
        self.press(next_open, facts);
    }

    fn pointer_down(self, event: &PointerEvent) {
        let pointer_type = event.pointer_type();
        let mut last_pointer = self.last_pointer;
        last_pointer.set(pointer_type.clone());
        self.note_open_method(&pointer_type);
        let is_virtual_any = is_virtual_pointer(event);
        self.context.navigation.trigger_pointer(is_virtual_any);
        let is_mouse_like = is_mouse_like(&pointer_type);
        let is_virtual = is_mouse_like && is_virtual_any;
        let pointer = virtual_or(is_virtual, pointer_type);
        let mut press_pointer = self.press_pointer;
        press_pointer.set(Some(pointer));
    }

    /// A `keydown`: typed characters find an item, and the arrow keys open
    /// the list or move its highlight.
    fn key_down(self, event: &KeyboardEvent) {
        self.context.typeahead.key_down(event);
        self.context.navigation.trigger_key_down(event);
        let mut press_pointer = self.press_pointer;
        press_pointer.set(None);
        let mut last_pointer = self.last_pointer;
        last_pointer.set(String::new());
    }

    /// The focus reaching the trigger: the field learns it, the popup
    /// comes into the page, hidden, so typing finds the items.
    fn focus(self, is_disabled: bool) {
        let select = self.context.select;
        if let Some(field) = select.field {
            field.set_focused(!is_disabled);
        }
        self.context.navigation.trigger_focus();
        let mut force_mount = select.force_mount;
        spawn(async move {
            wait_ms(0).await;
            let _ = force_mount.try_write().map(|mut held| *held = true);
        });
    }

    /// The focus leaving the trigger. The list takes the focus as it
    /// opens, which leaves the field focused; any other blur tells the
    /// field.
    fn blur(self) {
        let select = self.context.select;
        let is_open = select.is_open_now();
        if is_open {
            return;
        }
        select.blur_field();
    }

    /// The press of Floating UI's `useClick` on `mousedown`: the primary
    /// button toggles the list in the next frame, or at once for a screen
    /// reader.
    fn press_down(self, event: &MouseEvent) {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        let next_open = self.next_open(is_press);
        let pointer = self.press_pointer.cloned();
        let is_virtual = pointer.as_deref() == Some(VIRTUAL);
        let pointer_type = pointer.unwrap_or_default();
        let facts = EventFacts::click(MOUSE_DOWN, &pointer_type);
        if is_virtual {
            self.press(next_open, facts);
            return;
        }
        let run = self.next_frame();
        let pressed_at = now_ms();
        spawn(async move {
            let mut script = document::eval(NEXT_FRAME);
            let _ = script.recv::<bool>().await;
            let current = self.frame.try_peek().map(|frame| *frame);
            let is_current = current == Ok(run);
            if !is_current {
                return;
            }
            self.press(next_open, facts);
            self.context.select.date_open_from(pressed_at);
        });
    }

    fn next_open(self, counts_as_press: fn(&str) -> bool) -> bool {
        let select = self.context.select;
        let open = select.is_open_now();
        let opening_event = select.open_event.cloned();
        let opened_by_press = opening_event.map(counts_as_press);
        press_opens(TriggerPress {
            open,
            on_active_trigger: true,
            toggles: true,
            sticks_if_open: false,
            opened_by_press,
        })
    }

    fn press(self, next_open: bool, facts: EventFacts) {
        let select = self.context.select;
        select.set_open(next_open, OpenChangeReason::TriggerPress, facts);
    }

    fn next_frame(self) -> u64 {
        let mut frame = self.frame;
        let next = frame.cloned() + 1;
        frame.set(next);
        next
    }

    /// A press on a closed select's trigger: a release away from the
    /// trigger and the list closes the list the press opened, as Base UI's
    /// `SelectTrigger` watches the next `mouseup`.
    fn arm_release(self, trigger_id: &str) {
        let select = self.context.select;
        let is_open = select.is_open_now();
        if is_open {
            return;
        }
        let trigger_id = trigger_id.to_string();
        let positioner_id = select.positioner_id.cloned();
        // No popup of the select carries a root owner id, so the release
        // never lands in a menu tree.
        let root_id = String::new();
        spawn(async move {
            let mut script = document::eval(WATCH_RELEASE);
            let _ = script.send((trigger_id, positioner_id, root_id));
            let facts = script.recv::<ReleaseFacts>().await;
            let Ok(facts) = facts else {
                return;
            };
            self.released(facts);
        });
    }

    fn released(self, facts: ReleaseFacts) {
        let release = PressRelease {
            on_trigger: facts.on_trigger,
            in_positioner: facts.in_positioner,
            in_tree: false,
            within_trigger_bounds: facts.within_trigger_bounds,
        };
        let cancels = release_cancels_open(release);
        if !cancels {
            return;
        }
        let facts = EventFacts::click("mouseup", MOUSE);
        let select = self.context.select;
        select.set_open(false, OpenChangeReason::CancelOpen, facts);
    }

    fn note_open_method(self, interaction: &str) {
        let select = self.context.select;
        let is_open = select.is_open_now();
        if is_open {
            return;
        }
        let method = interaction_of(interaction);
        let mut open_method = select.open_method;
        open_method.set(method);
    }
}

/// The text of the value, as Base UI's `Select.Value`: the label of the
/// selected item, or the placeholder while none is. A select whose labels
/// are views draws the selected one. Other attributes reach its `<span>`.
#[component]
pub fn SelectValue(
    /// The span's classes.
    #[props(into)]
    class: Option<String>,
    /// What shows while no value is picked.
    #[props(into)]
    placeholder: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let select = use_select().select;
    let value = (select.value)();
    let has_value = has_selected_value(value.as_deref());
    let shows_placeholder = !has_value && placeholder.is_some();
    let labels = select.labels.read();
    let label = selected_label(value.as_deref(), &labels).to_string();
    drop(labels);
    let text = match shows_placeholder {
        true => placeholder.unwrap_or_default(),
        false => label,
    };
    let label_view = *select.label_view.peek();
    let drawn = label_view.filter(|_| has_value);
    let Some(label_view) = drawn else {
        return rsx! {
            span {
                class,
                "data-placeholder": presence(!has_value),
                ..attributes,
                {text}
            }
        };
    };
    let value = value.unwrap_or_default();
    rsx! {
        span {
            class,
            "data-placeholder": presence(!has_value),
            ..attributes,
            {label_view.call(value)}
        }
    }
}

/// The icon beside the value, as Base UI's `Select.Icon`: hidden from
/// screen readers. Other attributes reach its `<span>`.
#[component]
pub fn SelectIcon(
    /// The span's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let select = use_select().select;
    let is_open = select.is_open();
    rsx! {
        span {
            "aria-hidden": TRUE,
            class,
            "data-popup-open": open_attribute(is_open),
            ..attributes,
            {children}
        }
    }
}
