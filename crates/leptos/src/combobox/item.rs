//! The combobox's items and their indicator.

use std::sync::atomic::{AtomicU64, Ordering};

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::button::{ButtonElement, CompositeButtonState, composite_button_attributes};
use web_sys::{Element, Event};

use super::{ComboboxContext, Entry, use_combobox};
use crate::button::{bool_text, presence};
use crate::select::SelectedIndicator;

const OPTION: &str = "option";

/// The number of the next item, which keeps it apart from the others.
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// What an item's indicator reads.
#[derive(Clone, Copy)]
struct ItemState {
    selected: Signal<bool>,
}

/// One item of the list, as Base UI's `Combobox.Item`: a press picks its
/// value. The focus stays in the input, so the item is highlighted rather
/// than focused. Attributes given to it land on its `<div>`.
#[component]
pub fn ComboboxItem(
    /// The value the item holds.
    #[prop(into)]
    value: String,
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the item ignores presses. It can still be highlighted.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_combobox();
    let combobox = context.combobox;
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
        let value = item_value.get_value();
        combobox.join_item(Entry {
            number,
            element,
            value,
        });
    });
    on_cleanup(move || combobox.leave_item(number));
    let disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_root = combobox.disabled.get();
        own || from_root
    });
    let index = Memo::new(move |_| combobox.index_of(number));
    let highlighted = Memo::new(move |_| {
        let index = index.get();
        let active = combobox.active.get();
        index.is_some() && index == active
    });
    let selected = Signal::derive(move || {
        let values = combobox.values.get();
        item_value.with_value(|own| values.contains(own))
    });
    let id = move || {
        let index = index.get()?;
        Some(combobox.item_id(index))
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
    let item = Item {
        context,
        value: item_value,
        highlighted,
        disabled,
    };
    let state = ItemState { selected };
    view! {
        <AttributeInterceptor let:attrs>
            <div
                node_ref=node
                id=id
                role=OPTION
                aria-selected=aria_selected
                aria-disabled={aria_disabled}
                {..attrs}
                data-disabled=data_disabled
                data-selected=data_selected
                data-highlighted=data_highlighted
                class=move || class.get()
                on:pointerdown=move |event| item.pointer_down(&event)
                on:mousedown=move |event: ev::MouseEvent| event.prevent_default()
                on:click=move |event| item.click(&event)
                on:mouseup=move |event| item.mouse_up(&event)
                on:mousemove=move |event| item.mouse_move(&event)
                on:pointerleave=move |event| item.pointer_leave(&event)
            >
                {
                    let children = children.clone();
                    view! { <Provider value=state>{children()}</Provider> }
                }
            </div>
        </AttributeInterceptor>
    }
}

/// What an item's events read.
#[derive(Clone, Copy)]
struct Item {
    context: ComboboxContext,
    value: StoredValue<String>,
    highlighted: Memo<bool>,
    disabled: Signal<bool>,
}

impl Item {
    /// Whether a press leaves the value alone.
    fn ignores_press(self) -> bool {
        let is_disabled = self.disabled.get_untracked();
        let combobox = self.context.combobox;
        is_disabled || combobox.read_only
    }

    /// A press keeps the focus in the input, and the combobox learns which
    /// item it began on.
    fn pointer_down(self, event: &ev::PointerEvent) {
        let combobox = self.context.combobox;
        if event.is_primary() {
            let current = current_element(event.as_ref());
            combobox.pressed_item.set_value(current);
        }
        event.prevent_default();
    }

    /// A click picks the item, as Base UI's `commitSelection`.
    fn click(self, event: &ev::MouseEvent) {
        let is_disabled = self.disabled.get_untracked();
        if is_disabled {
            event.prevent_default();
            return;
        }
        if self.ignores_press() {
            return;
        }
        self.commit(event);
    }

    /// A release on a highlighted item that the press did not begin on
    /// picks it: a press that opened the list and slid onto an item.
    fn mouse_up(self, event: &ev::MouseEvent) {
        let combobox = self.context.combobox;
        let pressed = combobox.pressed_item.get_value();
        combobox.pressed_item.set_value(None);
        let current = current_element(event.as_ref());
        let started_here = pressed.is_some() && pressed == current;
        let is_primary = event.button() == 0;
        let is_highlighted = self.highlighted.get_untracked();
        let ignores = self.ignores_press();
        let skips_release = ignores || !is_primary;
        let skips_item = started_here || !is_highlighted;
        if skips_release || skips_item {
            return;
        }
        self.commit(event);
    }

    fn commit(self, event: &ev::MouseEvent) {
        let combobox = self.context.combobox;
        let value = self.value.get_value();
        let as_event: &Event = event.as_ref();
        combobox.pick(value, Some(as_event.clone()));
    }

    fn mouse_move(self, event: &ev::MouseEvent) {
        let Some(element) = current_element(event.as_ref()) else {
            return;
        };
        self.context.navigation.item_mouse_move(&element, event);
    }

    fn pointer_leave(self, event: &ev::PointerEvent) {
        self.context.navigation.item_pointer_leave(event);
    }
}

/// The element whose listener runs.
fn current_element(event: &Event) -> Option<Element> {
    let current = event.current_target()?;
    current.dyn_into::<Element>().ok()
}

/// Shows that its item holds a value, as Base UI's
/// `Combobox.ItemIndicator`: in the page while the item is selected, and
/// while it leaves.
#[component]
pub fn ComboboxItemIndicator(
    /// The indicator's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the indicator stays in the page while the item is not
    /// selected.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let state = use_context::<ItemState>();
    let state = state.expect("ComboboxItemIndicator is drawn inside ComboboxItem");
    view! {
        <SelectedIndicator selected=state.selected class=class keep_mounted=keep_mounted>
            {children()}
        </SelectedIndicator>
    }
}
