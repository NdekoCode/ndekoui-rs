//! The items of a select, as Base UI's `Select.Item`, `Select.ItemText`,
//! and `Select.ItemIndicator`.

use std::sync::atomic::{AtomicU64, Ordering};

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::button::{
    ButtonElement, ButtonState, CompositeButtonState, KeyEvent, KeyResponse, PressEvent,
    composite_button_attributes, composite_key_down, press,
};
use ndekoui_core::menu::item_tab_index;
use ndekoui_core::popup::OpenChangeReason;
use ndekoui_core::select::ReleaseGate;
use web_sys::{Element, HtmlElement, PointerEvent};

use super::{ItemEntry, SelectContext, use_select};
use crate::button::{KeyReading, bool_text, handle_key, handle_press, presence};
use crate::list_navigation::{is_virtual_click, pointer_type_value};
use crate::motion::use_transition_status;
use crate::typeahead::give_label;

const OPTION: &str = "option";
const TRUE: &str = "true";
const SPACE: &str = " ";
const TOUCH: &str = "touch";
const MOUSE: &str = "mouse";
const PRIMARY_BUTTONS: u16 = 1;

/// The number of the next item.
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// What an item's indicator reads.
#[derive(Clone, Copy)]
struct ItemState {
    selected: Signal<bool>,
}

/// One option of the list, as Base UI's `Select.Item`: a press, Enter or
/// Space picks its value and closes the list. Attributes given to it land
/// on its `<div>`.
#[component]
pub fn SelectItem(
    /// The value the item holds.
    #[prop(into)]
    value: String,
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the item ignores presses. It can still be highlighted.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The text typing matches, instead of the item's own text.
    #[prop(into, optional)]
    label: Option<String>,
    children: Children,
) -> impl IntoView {
    let context = use_select();
    let select = context.select;
    let number = NEXT_ITEM.fetch_add(1, Ordering::Relaxed);
    let node = NodeRef::<html::Div>::new();
    let item_value = StoredValue::new(value);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let loaded = node.get();
        let Some(loaded) = loaded else {
            return;
        };
        let element: Element = loaded.into();
        if let Some(label) = &label {
            give_label(&element, label);
        }
        let value = item_value.get_value();
        select.join_item(ItemEntry {
            number,
            element,
            value,
        });
    });
    on_cleanup(move || select.leave_item(number));
    let disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_root = select.disabled.get();
        own || from_root
    });
    let highlighted = Memo::new(move |_| {
        let index = select.index_of(number);
        let active = select.active.get();
        index.is_some() && index == active
    });
    let selected = Signal::derive(move || {
        let value = select.value.get();
        item_value.with_value(|own| value.as_deref() == Some(own.as_str()))
    });
    let item = Item {
        context,
        number,
        node,
        value: item_value,
        selected,
        highlighted,
        disabled,
        pointer: StoredValue::new(MOUSE.to_string()),
        allows_mouse_selection: StoredValue::new(false),
    };
    let keeps_tab_stop = Memo::new(move |_| {
        let index = select.index_of(number);
        let kept = select.kept_tab_stop.get();
        let is_kept = index.is_some() && index == kept;
        is_kept && select.opened_by_pointer()
    });
    let tab_index = move || {
        let is_open = select.open.get();
        let is_highlighted = highlighted.get();
        let is_kept = keeps_tab_stop.get();
        let is_stop = is_highlighted || is_kept;
        item_tab_index(is_open, is_stop, false)
    };
    let aria_selected = move || {
        let is_selected = selected.get();
        bool_text(is_selected)
    };
    let aria_disabled = move || {
        let is_disabled = disabled.get();
        let composite = CompositeButtonState {
            disabled: is_disabled,
            focusable_when_disabled: Some(true),
        };
        let attributes = composite_button_attributes(ButtonElement::Other, composite);
        attributes.aria_disabled.map(bool_text)
    };
    let data_disabled = move || {
        let is_disabled = disabled.get();
        presence(is_disabled)
    };
    let data_selected = move || {
        let is_selected = selected.get();
        presence(is_selected)
    };
    let data_highlighted = move || {
        let is_highlighted = highlighted.get();
        presence(is_highlighted)
    };
    let state = ItemState { selected };
    view! {
        <div
            node_ref=node
            role=OPTION
            aria-selected=aria_selected
            aria-disabled=aria_disabled
            tabindex=tab_index
            data-disabled=data_disabled
            data-selected=data_selected
            data-highlighted=data_highlighted
            class=move || class.get()
            on:click=move |event| item.click(event)
            on:keydown=move |event| item.key_down(event)
            on:focus=move |event| item.focus(&event)
            on:mousemove=move |event| item.mouse_move(&event)
            on:pointerleave=move |event| item.pointer_leave(&event)
            on:pointerenter=move |event| item.pointer_enter(&event)
            on:pointerdown=move |event| item.pointer_down(event)
            on:pointermove=move |event| item.pointer_move(&event)
            on:mouseup=move |_| item.mouse_up()
        >
            <Provider value=state>{children()}</Provider>
        </div>
    }
}

/// What an item keeps between the events of a press.
#[derive(Clone, Copy)]
struct Item {
    context: SelectContext,
    number: u64,
    node: NodeRef<html::Div>,
    value: StoredValue<String>,
    selected: Signal<bool>,
    highlighted: Memo<bool>,
    disabled: Signal<bool>,
    /// The pointer type of the last press or entry.
    pointer: StoredValue<String>,
    /// Whether a click picks the item: a press began on it.
    allows_mouse_selection: StoredValue<bool>,
}

impl Item {
    fn element(self) -> Option<HtmlElement> {
        let loaded = self.node.get_untracked()?;
        Some(loaded.into())
    }

    fn button_state(self) -> ButtonState {
        ButtonState {
            disabled: self.disabled.get_untracked(),
            focusable_when_disabled: true,
        }
    }

    /// A click: the button lets it through unless the item is disabled,
    /// then it picks the item when a press began on it, or when a key or a
    /// screen reader pressed it.
    fn click(self, event: ev::MouseEvent) {
        let response = press(self.button_state(), PressEvent::Click);
        let picks = Callback::new(move |event: ev::MouseEvent| self.pick_on_click(&event));
        handle_press(response, event, Some(picks));
    }

    /// Base UI's `SelectItem` `onClick`, then the list's, which focuses
    /// the item for Safari.
    fn pick_on_click(self, event: &ev::MouseEvent) {
        let pointer = self.pointer.get_value();
        let is_mouse_click = pointer != TOUCH;
        let click_pointer = pointer_type_value(event.as_ref());
        let has_click_pointer = click_pointer.is_some();
        let is_highlighted = self.highlighted.get_untracked();
        let is_virtual = is_virtual_click(event);
        let reads_as_virtual = has_click_pointer || is_highlighted;
        let is_virtual_mouse_click = is_mouse_click && is_virtual && reads_as_virtual;
        let allows = self.allows_mouse_selection.get_value();
        let is_invalid_mouse_click = is_mouse_click && !is_virtual_mouse_click && !allows;
        self.allows_mouse_selection.set_value(false);
        let is_disabled = self.disabled.get_untracked();
        let ignores = is_disabled || is_invalid_mouse_click;
        if !ignores {
            self.commit(event);
        }
        let Some(element) = self.element() else {
            return;
        };
        self.context.navigation.item_click(element.as_ref());
    }

    /// Picks the item's value and closes the list, Base UI's
    /// `commitSelection`.
    fn commit(self, event: &ev::MouseEvent) {
        let select = self.context.select;
        let is_disabled = select.disabled.get_untracked();
        let locks = is_disabled || select.read_only;
        if locks {
            return;
        }
        let value = self.value.get_value();
        select.set_value(Some(value));
        let event: &web_sys::Event = event.as_ref();
        select.set_open(false, OpenChangeReason::ItemPress, Some(event.clone()));
    }

    /// A `keydown`: the item takes the highlight, Space types while the
    /// user is typing, and Enter or Space press it.
    fn key_down(self, event: ev::KeyboardEvent) {
        let select = self.context.select;
        let index = select.index_of(self.number);
        select.highlight(index);
        let typing = select.typing;
        let page_element = self.element();
        let reading = KeyReading {
            element: ButtonElement::Other,
            state: self.button_state(),
            page_element: page_element.as_ref(),
        };
        let stops_typed_space = Callback::new(move |event: ev::KeyboardEvent| {
            let is_space = event.key() == SPACE;
            let is_typing = typing.get_value();
            let types_space = is_space && is_typing;
            if types_space {
                event.prevent_default();
            }
        });
        handle_key(reading, &event, Some(stops_typed_space), item_key_down);
    }

    fn focus(self, event: &ev::FocusEvent) {
        let Some(element) = self.element() else {
            return;
        };
        self.context.select.spend_tab_stop();
        self.context
            .navigation
            .item_focus(element.as_ref(), event.as_ref());
    }

    fn mouse_move(self, event: &ev::MouseEvent) {
        let Some(element) = self.element() else {
            return;
        };
        self.context
            .navigation
            .item_mouse_move(element.as_ref(), event);
    }

    fn pointer_leave(self, event: &ev::PointerEvent) {
        self.context.navigation.item_pointer_leave(event);
    }

    fn pointer_enter(self, event: &ev::PointerEvent) {
        self.pointer.set_value(event.pointer_type());
    }

    fn pointer_down(self, event: ev::PointerEvent) {
        self.pointer.set_value(event.pointer_type());
        self.allows_mouse_selection.set_value(true);
        self.reset_drag();
        let response = press(self.button_state(), PressEvent::PointerDown);
        handle_press(response, event, None);
    }

    /// A drag over the items with the primary button held: far enough, a
    /// release over another item picks it.
    fn pointer_move(self, event: &PointerEvent) {
        let is_mouse = event.pointer_type() == MOUSE;
        let holds_primary = event.buttons() == PRIMARY_BUTTONS;
        let drags = is_mouse && holds_primary;
        if !drags {
            return;
        }
        let movement = movement_y_of(event);
        let _ = self
            .context
            .select
            .release
            .try_update_value(|gate| gate.drag(movement));
    }

    /// A release over the item, from a press that began on the trigger:
    /// it picks the item once the gate allows it.
    fn mouse_up(self) {
        self.reset_drag();
        let is_disabled = self.disabled.get_untracked();
        let pointer = self.pointer.get_value();
        let is_touch = pointer == TOUCH;
        let ignores = is_disabled || is_touch;
        if ignores {
            return;
        }
        let pressed_here = self.allows_mouse_selection.get_value();
        if pressed_here {
            return;
        }
        let is_selected = self.selected.get_untracked();
        let gate = self.context.select.release.get_value();
        let picks = gate.release_picks(is_selected);
        if !picks {
            return;
        }
        self.allows_mouse_selection.set_value(true);
        if let Some(element) = self.element() {
            element.click();
        }
        self.allows_mouse_selection.set_value(false);
    }

    fn reset_drag(self) {
        let _ = self
            .context
            .select
            .release
            .try_update_value(ReleaseGate::reset_drag);
    }
}

/// The `movementY` of a pointer event.
fn movement_y_of(event: &PointerEvent) -> f64 {
    let mouse: &web_sys::MouseEvent = event.unchecked_ref();
    f64::from(mouse.movement_y())
}

/// An item's `keydown`: Enter and Space press it, unless Space is typed to
/// find an item.
fn item_key_down(element: ButtonElement, state: ButtonState, event: KeyEvent) -> KeyResponse {
    let composite = CompositeButtonState {
        disabled: state.disabled,
        focusable_when_disabled: Some(state.focusable_when_disabled),
    };
    composite_key_down(element, composite, event, true)
}

/// The item's text, as Base UI's `Select.ItemText`. Attributes given to it
/// land on its `<div>`.
#[component]
pub fn SelectItemText(
    /// The text's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! { <div class=move || class.get()>{children()}</div> }
}

/// Shows that its item holds the value, as Base UI's
/// `Select.ItemIndicator`: in the page while the item is selected and
/// while it leaves. Attributes given to it land on its `<span>`.
#[component]
pub fn SelectItemIndicator(
    /// The indicator's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the indicator stays in the page while unselected.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let state = use_context::<ItemState>();
    let state = state.expect("SelectItemIndicator is drawn inside SelectItem");
    view! {
        <SelectedIndicator selected=state.selected class=class keep_mounted=keep_mounted>
            {children()}
        </SelectedIndicator>
    }
}

/// The indicator of an item that holds a value, as Base UI's shared
/// `ItemIndicator`, which the select and the combobox draw: in the page
/// while `selected` and while it leaves.
#[component]
pub(crate) fn SelectedIndicator(
    /// Whether the item holds a value.
    selected: Signal<bool>,
    /// The indicator's classes.
    class: MaybeProp<String>,
    /// Whether the indicator stays in the page while unselected.
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let transition = use_transition_status(selected);
    let shows = move || {
        let is_mounted = transition.is_mounted();
        keep_mounted || is_mounted
    };
    let data_selected = move || {
        let is_selected = selected.get();
        presence(is_selected)
    };
    let starting = move || transition.starting_style();
    let ending = move || transition.ending_style();
    view! {
        <Show when=shows>
            <span
                node_ref=transition.node()
                aria-hidden=TRUE
                data-selected=data_selected
                data-starting-style=starting
                data-ending-style=ending
                class=move || class.get()
            >
                {children()}
            </span>
        </Show>
    }
}
