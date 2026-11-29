//! The items of a select, as Base UI's `Select.Item`, `Select.ItemText`,
//! and `Select.ItemIndicator`.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, CompositeButtonState, PressEvent, composite_button_attributes,
    press,
};
use ndekoui_core::menu::item_tab_index;
use ndekoui_core::popup::OpenChangeReason;

use super::{EventFacts, ITEM_ATTRIBUTE, Select, SelectContext, use_select};
use crate::button::{bool_text, handle_key, presence};
use crate::menu::{click_as_mouse, item_key_down, stop_typed_space};
use crate::motion::use_transition_status;

const OPTION: &str = "option";
const TRUE: &str = "true";
const TOUCH: &str = "touch";
const MOUSE: &str = "mouse";
const CLICK: &str = "click";
const ENTER: &str = "Enter";
const SPACE: &str = " ";

/// The number of the next item.
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// What an item's indicator reads.
#[derive(Clone, Copy)]
struct ItemState {
    selected: Memo<bool>,
}

/// What an item keeps between the events of a press.
#[derive(Clone, Copy)]
struct Item {
    context: SelectContext,
    mark: CopyValue<String>,
    value: CopyValue<String>,
    selected: Memo<bool>,
    disabled: Memo<bool>,
    /// The pointer type of the last press or entry, empty after a key.
    pointer: CopyValue<String>,
    /// Whether a press began on the item, which a release over it then
    /// ends as a click.
    pressed_here: CopyValue<bool>,
}

/// One option of the list, as Base UI's `Select.Item`: a press, Enter or
/// Space picks its value and closes the list. Other attributes reach its
/// `<div>`.
#[component]
pub fn SelectItem(
    /// The value the item holds.
    #[props(into)]
    value: String,
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the item ignores presses. It can still be highlighted.
    #[props(default)]
    disabled: bool,
    /// The text typing matches, instead of the item's own text.
    #[props(into)]
    label: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_select();
    let select = context.select;
    let navigation = context.navigation;
    let number = use_hook(|| NEXT_ITEM.fetch_add(1, Ordering::Relaxed));
    let mark = use_hook(move || CopyValue::new(select.item_mark(number)));
    use_hook(move || {
        let held = mark.cloned();
        select.set_label(&held, label);
    });
    let held_value = use_hook(|| CopyValue::new(value.clone()));
    // Effects run once the page has the render, and never on the server.
    let follow_value = use_reactive((&value,), move |(value,)| {
        let mut held = held_value;
        held.set(value.clone());
        select.join_value(mark.cloned(), value);
    });
    use_effect(follow_value);
    use_drop(move || {
        let held = mark.cloned();
        select.leave_value(&held);
        select.set_label(&held, None);
        select.items_changed();
    });
    let is_disabled_memo = use_memo(use_reactive((&disabled,), move |(own,)| {
        let from_root = (select.disabled)();
        own || from_root
    }));
    let highlighted = use_memo(move || {
        let held = mark.read();
        let index = select.index_of(&held);
        let active = (select.active)();
        index.is_some() && index == active
    });
    let keeps_tab_stop = use_memo(move || {
        let held = mark.read();
        let index = select.index_of(&held);
        let kept = (select.kept_tab_stop)();
        let is_kept = index.is_some() && index == kept;
        is_kept && select.opened_by_pointer()
    });
    let selected = use_memo(move || {
        let value = (select.value)();
        let own = held_value.read();
        value.as_deref() == Some(own.as_str())
    });
    use_context_provider(|| ItemState { selected });
    let item = use_hook(|| Item {
        context,
        mark,
        value: held_value,
        selected,
        disabled: is_disabled_memo,
        pointer: CopyValue::new(MOUSE.to_string()),
        pressed_here: CopyValue::new(false),
    });
    let is_disabled = is_disabled_memo();
    let is_highlighted = highlighted();
    let is_selected = selected();
    let is_open = select.is_open();
    let is_kept = keeps_tab_stop();
    let is_stop = is_highlighted || is_kept;
    let tab_index = item_tab_index(is_open, is_stop, false);
    let composite = CompositeButtonState {
        disabled: is_disabled,
        focusable_when_disabled: Some(true),
    };
    let base = composite_button_attributes(ButtonElement::Other, composite);
    let aria_disabled = base.aria_disabled.map(bool_text);
    let state = ButtonState {
        disabled: is_disabled,
        focusable_when_disabled: true,
    };
    let mark_value = mark.cloned();
    let mounted = move |_event: MountedEvent| select.items_changed();
    let click = move |event: MouseEvent| {
        let response = press(state, PressEvent::Click);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        item.click();
    };
    let key_down = move |event: KeyboardEvent| {
        let pressed_highlight = item.press_highlighted(&event);
        if pressed_highlight {
            return;
        }
        item.key_down(&event, is_disabled);
        handle_key(ButtonElement::Other, state, event, None, item_key_down);
    };
    let focus = move |_event: FocusEvent| {
        let held = mark.read();
        let index = select.index_of_now(&held);
        drop(held);
        let Some(index) = index else {
            return;
        };
        select.spend_tab_stop();
        navigation.item_focus(index);
    };
    let blur = move |_event: FocusEvent| navigation.item_blur();
    let mouse_move = move |_event: MouseEvent| {
        let held = mark.read();
        let index = select.index_of_now(&held);
        drop(held);
        if let Some(index) = index {
            navigation.item_mouse_move(index);
        }
    };
    let pointer_enter = move |event: PointerEvent| {
        let mut pointer = item.pointer;
        pointer.set(event.pointer_type());
        navigation.item_pointer_enter();
    };
    let pointer_leave = move |event: PointerEvent| {
        navigation.item_pointer_leave(event.pointer_type());
    };
    let pointer_down = move |event: PointerEvent| {
        item.pointer_down(&event);
        let response = press(state, PressEvent::PointerDown);
        if response.prevent_default {
            event.prevent_default();
        }
    };
    let pointer_move = move |event: PointerEvent| item.pointer_move(&event);
    let mouse_up = move |event: MouseEvent| item.mouse_up(&event);
    rsx! {
        div {
            role: OPTION,
            "aria-selected": bool_text(is_selected),
            "aria-disabled": aria_disabled,
            tabindex: tab_index,
            "data-disabled": presence(is_disabled),
            "data-selected": presence(is_selected),
            "data-highlighted": presence(is_highlighted),
            class,
            "data-ndekoui-select-item": mark_value,
            onmounted: mounted,
            onclick: click,
            onkeydown: key_down,
            onfocus: focus,
            onblur: blur,
            onmousemove: mouse_move,
            onpointerenter: pointer_enter,
            onpointerleave: pointer_leave,
            onpointerdown: pointer_down,
            onpointermove: pointer_move,
            onmouseup: mouse_up,
            ..attributes,
            {children}
        }
    }
}

impl Item {
    fn select(self) -> Select {
        self.context.select
    }

    /// A click picks the item, then the list focuses it for Safari. A
    /// click reaches the item after a press that began on it, after a key,
    /// or from a screen reader, which Base UI's `SelectItem` all lets
    /// through.
    fn click(self) {
        let mut pressed_here = self.pressed_here;
        pressed_here.set(false);
        let is_disabled = *self.disabled.peek();
        if !is_disabled {
            self.commit();
        }
        let select = self.select();
        let held = self.mark.read();
        let index = select.index_of_now(&held);
        drop(held);
        if let Some(index) = index {
            self.context.navigation.item_click(index);
        }
    }

    /// Picks the item's value and closes the list, Base UI's
    /// `commitSelection`.
    fn commit(self) {
        let select = self.select();
        let is_disabled = *select.disabled.peek();
        let locks = is_disabled || select.read_only;
        if locks {
            return;
        }
        let value = self.value.cloned();
        select.set_value(Some(value));
        let pointer = self.pointer.cloned();
        let facts = EventFacts::click(CLICK, &pointer);
        select.set_open(false, OpenChangeReason::ItemPress, facts);
    }

    /// Enter or Space on the item that still has the focus while the
    /// highlight has moved on: Dioxus moves the focus a moment after the
    /// arrow key that moved the highlight, so a quick press would pick the
    /// item left behind. The highlighted item is picked instead, as it
    /// would have the focus in React. Tells whether it handled the key.
    fn press_highlighted(self, event: &KeyboardEvent) -> bool {
        let key = event.key().to_string();
        let is_enter = key == ENTER;
        let is_space = key == SPACE;
        let select = self.select();
        let is_typing = select.typing.cloned();
        let types_space = is_space && is_typing;
        let presses = is_enter || is_space;
        let reaches = presses && !types_space;
        if !reaches {
            return false;
        }
        let held = self.mark.read();
        let own = select.index_of_now(&held);
        drop(held);
        let active = *select.active.peek();
        let Some(active) = active else {
            return false;
        };
        let is_own = own == Some(active);
        if is_own {
            return false;
        }
        event.prevent_default();
        select.commit_index(active);
        true
    }

    /// A `keydown`: the item takes the highlight, and Space types while
    /// the user is typing.
    fn key_down(self, event: &KeyboardEvent, is_disabled: bool) {
        let mut pointer = self.pointer;
        pointer.set(String::new());
        let select = self.select();
        let held = self.mark.read();
        let index = select.index_of_now(&held);
        drop(held);
        select.highlight(index);
        if !is_disabled {
            stop_typed_space(event, select.typing.cloned());
        }
    }

    fn pointer_down(self, event: &PointerEvent) {
        let mut pointer = self.pointer;
        pointer.set(event.pointer_type());
        let mut pressed_here = self.pressed_here;
        pressed_here.set(true);
        self.reset_drag();
    }

    /// A drag over the items with the primary button held: far enough, a
    /// release over another item picks it.
    fn pointer_move(self, event: &PointerEvent) {
        let is_mouse = event.pointer_type() == MOUSE;
        let buttons = event.held_buttons();
        let holds_primary = buttons.contains(MouseButton::Primary);
        let holds_only_primary = holds_primary && buttons.len() == 1;
        let drags = is_mouse && holds_only_primary;
        if !drags {
            return;
        }
        let select = self.select();
        let screen_y = event.screen_coordinates().y;
        let mut last = select.drag_screen_y;
        let previous = last.cloned();
        last.set(Some(screen_y));
        let Some(previous) = previous else {
            return;
        };
        let movement = screen_y - previous;
        let mut release = select.release;
        release.write().drag(movement);
    }

    /// A release over the item, from a press that began on the trigger:
    /// it picks the item once the gate allows it.
    fn mouse_up(self, event: &MouseEvent) {
        self.reset_drag();
        let is_disabled = *self.disabled.peek();
        let pointer = self.pointer.cloned();
        let is_touch = pointer == TOUCH;
        let ignores = is_disabled || is_touch;
        if ignores {
            return;
        }
        let pressed_here = self.pressed_here.cloned();
        if pressed_here {
            return;
        }
        let is_selected = *self.selected.peek();
        let select = self.select();
        let mut gate = select.release.cloned();
        let waited = select.open_long_enough_now();
        if waited {
            gate.open_long_enough();
        }
        let picks = gate.release_picks(is_selected);
        if !picks {
            return;
        }
        let mut pointer = self.pointer;
        pointer.set(MOUSE.to_string());
        let held = self.mark.cloned();
        click_as_mouse(ITEM_ATTRIBUTE, &held, event);
    }

    fn reset_drag(self) {
        let select = self.select();
        let mut release = select.release;
        release.write().reset_drag();
        let mut last = select.drag_screen_y;
        last.set(None);
    }
}

/// The item's text, as Base UI's `Select.ItemText`. Other attributes
/// reach its `<div>`.
#[component]
pub fn SelectItemText(
    /// The text's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { class, ..attributes, {children} }
    }
}

/// Shows that its item holds the value, as Base UI's
/// `Select.ItemIndicator`: in the page while the item is selected and
/// while it leaves. Other attributes reach its `<span>`.
#[component]
pub fn SelectItemIndicator(
    /// The indicator's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the indicator stays in the page while unselected.
    #[props(default)]
    keep_mounted: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = try_use_context::<ItemState>();
    let state = state.expect("SelectItemIndicator is drawn inside SelectItem");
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

/// The indicator of an item that holds a value, as Base UI's shared
/// `ItemIndicator`, which the select and the combobox draw: in the page
/// while `selected` and while it leaves.
#[component]
pub(crate) fn SelectedIndicator(
    /// Whether the item holds a value.
    selected: bool,
    /// The indicator's classes.
    class: Option<String>,
    /// Whether the indicator stays in the page while unselected.
    keep_mounted: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let transition = use_transition_status(selected);
    let is_mounted = transition.is_mounted();
    let shows = keep_mounted || is_mounted;
    if !shows {
        return rsx! {};
    }
    rsx! {
        span {
            "aria-hidden": TRUE,
            class,
            "data-selected": presence(selected),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            ..attributes,
            {children}
        }
    }
}
