//! The combobox's items and their indicator, as Base UI's
//! `Combobox.Item` and `Combobox.ItemIndicator`.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::button::{ButtonElement, CompositeButtonState, composite_button_attributes};

use super::{ComboboxContext, pointer_interaction, use_combobox};
use crate::button::{bool_text, presence};
use crate::select::SelectedIndicator;

const OPTION: &str = "option";
const MOUSE: &str = "mouse";

static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// What an item tells its indicator.
#[derive(Clone, Copy)]
struct ItemState {
    selected: Memo<bool>,
}

/// An item of the list, as Base UI's `Combobox.Item`: the highlight
/// follows the pointer and the arrow keys while the focus stays in the
/// input, and a press picks its value.
#[component]
pub fn ComboboxItem(
    /// The value the item picks.
    #[props(into)]
    value: String,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_combobox();
    let combobox = context.combobox;
    let number = use_hook(|| NEXT_ITEM.fetch_add(1, Ordering::Relaxed));
    let mark = use_hook(move || CopyValue::new(combobox.item_mark(number)));
    let held_value = use_hook(|| CopyValue::new(value.clone()));
    // Effects run once the page has the render, and never on the server.
    let follow_value = use_reactive((&value,), move |(value,)| {
        let mut held = held_value;
        held.set(value.clone());
        combobox.join_value(mark.cloned(), value);
        combobox.items_changed();
    });
    use_effect(follow_value);
    use_drop(move || {
        let held = mark.cloned();
        combobox.leave_value(&held);
        combobox.items_changed();
    });
    let is_disabled_memo = use_memo(use_reactive((&disabled,), move |(own,)| {
        let from_root = (combobox.disabled)();
        own || from_root
    }));
    let index = use_memo(move || {
        let held = mark.read();
        combobox.index_of(&held)
    });
    let highlighted = use_memo(move || {
        let index = index();
        let active = (combobox.active)();
        index.is_some() && index == active
    });
    // The list draws its items without keys, so an item can take another
    // value as the query changes: the memo follows the prop.
    let selected = use_memo(use_reactive((&value,), move |(own,)| {
        let values = combobox.values.read();
        values.contains(&own)
    }));
    use_context_provider(|| ItemState { selected });
    let item = use_hook(|| Item {
        context,
        mark,
        value: held_value,
        highlighted,
        disabled: is_disabled_memo,
        pointer: CopyValue::new(MOUSE.to_string()),
    });
    let is_disabled = is_disabled_memo();
    let is_highlighted = highlighted();
    let is_selected = selected();
    let composite = CompositeButtonState {
        disabled: is_disabled,
        focusable_when_disabled: Some(true),
    };
    let base = composite_button_attributes(ButtonElement::Other, composite);
    let aria_disabled = base.aria_disabled.map(bool_text);
    let id = index().map(|index| combobox.item_id(index));
    let mark_value = mark.cloned();
    let mounted = move |_event: MountedEvent| combobox.items_changed();
    let pointer_down = move |event: PointerEvent| item.pointer_down(&event);
    let mouse_down = move |event: MouseEvent| event.prevent_default();
    let click = move |event: MouseEvent| item.click(&event);
    let mouse_up = move |event: MouseEvent| item.mouse_up(&event);
    let mouse_move = move |_event: MouseEvent| item.mouse_move();
    let pointer_enter = move |event: PointerEvent| {
        let mut pointer = item.pointer;
        pointer.set(event.pointer_type());
        context.navigation.item_pointer_enter();
    };
    let pointer_leave = move |event: PointerEvent| {
        context.navigation.item_pointer_leave(event.pointer_type());
    };
    rsx! {
        div {
            id,
            role: OPTION,
            "aria-selected": bool_text(is_selected),
            "aria-disabled": aria_disabled,
            "data-disabled": presence(is_disabled),
            "data-selected": presence(is_selected),
            "data-highlighted": presence(is_highlighted),
            class,
            "data-ndekoui-combobox-item": mark_value,
            onmounted: mounted,
            onpointerdown: pointer_down,
            onmousedown: mouse_down,
            onclick: click,
            onmouseup: mouse_up,
            onmousemove: mouse_move,
            onpointerenter: pointer_enter,
            onpointerleave: pointer_leave,
            ..attributes,
            {children}
        }
    }
}

/// What an item's listeners share.
#[derive(Clone, Copy)]
struct Item {
    context: ComboboxContext,
    mark: CopyValue<String>,
    value: CopyValue<String>,
    highlighted: Memo<bool>,
    disabled: Memo<bool>,
    pointer: CopyValue<String>,
}

impl Item {
    fn ignores_press(self) -> bool {
        let is_disabled = *self.disabled.peek();
        let combobox = self.context.combobox;
        is_disabled || combobox.read_only
    }

    fn pointer_down(self, event: &PointerEvent) {
        let combobox = self.context.combobox;
        let mut pointer = self.pointer;
        pointer.set(event.pointer_type());
        if event.is_primary() {
            let mut pressed = combobox.pressed_item;
            pressed.set(Some(self.mark.cloned()));
        }
        event.prevent_default();
    }

    fn click(self, event: &MouseEvent) {
        let is_disabled = *self.disabled.peek();
        if is_disabled {
            event.prevent_default();
            return;
        }
        if self.ignores_press() {
            return;
        }
        self.commit();
    }

    /// A release on the highlighted item picks it, unless the press
    /// started on it: its click picks it then.
    fn mouse_up(self, event: &MouseEvent) {
        let combobox = self.context.combobox;
        let mut pressed = combobox.pressed_item;
        let started = pressed.cloned();
        pressed.set(None);
        let own = self.mark.cloned();
        let started_here = started.as_deref() == Some(own.as_str());
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        let is_highlighted = *self.highlighted.peek();
        let ignores = self.ignores_press();
        let skips_release = ignores || !is_primary;
        let skips_item = started_here || !is_highlighted;
        if skips_release || skips_item {
            return;
        }
        self.commit();
    }

    fn commit(self) {
        let combobox = self.context.combobox;
        let value = self.value.cloned();
        let pointer = self.pointer.cloned();
        combobox.pick(value, pointer_interaction(&pointer));
    }

    fn mouse_move(self) {
        let combobox = self.context.combobox;
        let held = self.mark.read();
        let index = combobox.index_of_now(&held);
        drop(held);
        let Some(index) = index else {
            return;
        };
        self.context.navigation.item_mouse_move(index);
    }
}

/// Base UI's `Combobox.ItemIndicator`: in the page while its item holds a
/// chosen value.
#[component]
pub fn ComboboxItemIndicator(
    #[props(into)] class: Option<String>,
    /// Whether the indicator stays in the page while unselected.
    #[props(default)]
    keep_mounted: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = try_use_context::<ItemState>();
    let state = state.expect("ComboboxItemIndicator is drawn inside ComboboxItem");
    let is_selected = (state.selected)();
    rsx! {
        SelectedIndicator {
            selected: is_selected,
            class,
            keep_mounted,
            attributes,
            {children}
        }
    }
}
