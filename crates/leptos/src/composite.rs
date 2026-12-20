use std::cmp::Ordering as PageOrder;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::composite::{
    CompositeItem as ItemState, CompositeOptions, Modifiers, composite_key_down,
    highlight_after_change, initial_highlight, item_tab_index,
};
use web_sys::{HtmlElement, KeyboardEvent, Node};

static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
struct Entry {
    number: u64,
    element: HtmlElement,
    flags: ItemFlags,
}

impl Entry {
    fn state(&self) -> ItemState {
        let disabled = self.flags.disabled.get_untracked();
        let active = self.flags.active.get_untracked();
        ItemState { disabled, active }
    }
}

#[derive(Clone, Copy)]
struct ItemFlags {
    disabled: Signal<bool>,
    active: Signal<bool>,
}

#[derive(Clone, Copy)]
pub struct Composite {
    options: Signal<CompositeOptions>,
    entries: RwSignal<Vec<Entry>, LocalStorage>,
    highlighted: RwSignal<usize>,
    highlighted_number: StoredValue<Option<u64>>,
    has_first_place: StoredValue<bool>,
}

impl Composite {
    pub fn key_down(self, event: &KeyboardEvent) {
        let options = self.options.get_untracked();
        let key = event.key();
        let modifiers = modifiers_of(event);
        let highlighted = self.highlighted.get_untracked();
        let items = self.item_states();
        let target = composite_key_down(options, &key, modifiers, highlighted, &items);
        let Some(target) = target else {
            return;
        };
        event.stop_propagation();
        event.prevent_default();
        self.highlight(target);
        let element = self.element_at(target);
        queue_microtask(move || {
            focus(element);
        });
    }

    fn position_of(self, number: u64) -> Option<usize> {
        self.entries
            .with(|entries| entries.iter().position(|entry| entry.number == number))
    }

    fn position_of_untracked(self, number: u64) -> Option<usize> {
        self.entries
            .with_untracked(|entries| entries.iter().position(|entry| entry.number == number))
    }

    fn item_states(self) -> Vec<ItemState> {
        self.entries
            .with_untracked(|entries| entries.iter().map(Entry::state).collect())
    }

    fn element_at(self, position: usize) -> Option<HtmlElement> {
        self.entries.with_untracked(|entries| {
            let entry = entries.get(position)?;
            Some(entry.element.clone())
        })
    }

    fn number_at(self, position: usize) -> Option<u64> {
        self.entries.with_untracked(|entries| {
            let entry = entries.get(position)?;
            Some(entry.number)
        })
    }

    fn highlight(self, position: usize) {
        let number = self.number_at(position);
        self.highlighted_number.set_value(number);
        let current = self.highlighted.get_untracked();
        let has_moved = current != position;
        if has_moved {
            self.highlighted.set(position);
        }
    }

    fn join(self, number: u64, element: HtmlElement, flags: ItemFlags) {
        let entry = Entry {
            number,
            element,
            flags,
        };
        self.entries.update(|entries| {
            entries.retain(|held| held.number != number);
            entries.push(entry);
            entries.sort_by(|first, second| {
                page_order(first.element.as_ref(), second.element.as_ref())
            });
        });
    }

    fn leave(self, number: u64) {
        self.entries.try_update(|entries| {
            entries.retain(|held| held.number != number);
        });
    }

    fn follow_items(self) {
        let items = self.item_states();
        let has_no_item = items.is_empty();
        if has_no_item {
            return;
        }
        let highlighted = self.highlighted.get_untracked();
        let has_first_place = self.has_first_place.get_value();
        if !has_first_place {
            self.has_first_place.set_value(true);
            let first = initial_highlight(&items, highlighted);
            self.highlight(first);
            return;
        }
        let kept_number = self.highlighted_number.get_value();
        let kept = kept_number.and_then(|number| self.position_of_untracked(number));
        let next = highlight_after_change(&items, highlighted, kept);
        self.highlight(next);
    }
}

pub fn use_composite(options: impl Into<Signal<CompositeOptions>>) -> Composite {
    let composite = Composite {
        options: options.into(),
        entries: RwSignal::new_local(Vec::new()),
        highlighted: RwSignal::new(0),
        highlighted_number: StoredValue::new(None),
        has_first_place: StoredValue::new(false),
    };
    Effect::new(move |_| {
        composite.entries.track();
        composite.follow_items();
    });
    composite
}

#[derive(Clone, Copy)]
pub struct CompositeItem {
    composite: Composite,
    number: u64,
}

impl CompositeItem {
    pub fn tab_index(self) -> i32 {
        let position = self.composite.position_of(self.number);
        let highlighted = self.composite.highlighted.get();
        let is_highlighted = position == Some(highlighted);
        item_tab_index(is_highlighted)
    }

    pub fn take_tab_stop(self) {
        let position = self.composite.position_of_untracked(self.number);
        let Some(position) = position else {
            return;
        };
        self.composite.highlight(position);
    }
}

pub fn use_composite_item<E>(
    composite: Composite,
    node: NodeRef<E>,
    disabled: Signal<bool>,
    active: Signal<bool>,
) -> CompositeItem
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let number = next_item_number();
    let flags = ItemFlags { disabled, active };
    Effect::new(move |_| {
        let loaded = node.get();
        let Some(loaded) = loaded else {
            return;
        };
        let element: HtmlElement = loaded.unchecked_into();
        composite.join(number, element, flags);
    });
    on_cleanup(move || {
        composite.leave(number);
    });
    CompositeItem { composite, number }
}

fn next_item_number() -> u64 {
    NEXT_ITEM.fetch_add(1, Ordering::Relaxed)
}

fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    Modifiers {
        shift: event.shift_key(),
        control: event.ctrl_key(),
        alt: event.alt_key(),
        meta: event.meta_key(),
    }
}

pub(crate) fn page_order(first: &Node, second: &Node) -> PageOrder {
    let position = first.compare_document_position(second);
    let following = position & Node::DOCUMENT_POSITION_FOLLOWING;
    let second_follows = following != 0;
    if second_follows {
        return PageOrder::Less;
    }
    let preceding = position & Node::DOCUMENT_POSITION_PRECEDING;
    let second_precedes = preceding != 0;
    if second_precedes {
        return PageOrder::Greater;
    }
    PageOrder::Equal
}

fn focus(element: Option<HtmlElement>) {
    let Some(element) = element else {
        return;
    };
    let _ = element.focus();
}
