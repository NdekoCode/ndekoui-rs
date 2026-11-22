//! The headless composite: Base UI's `CompositeRoot` and `CompositeItem`,
//! for Leptos. The items of a group share one tab stop, which the arrow
//! keys, Home and End move from item to item, as in a toggle group. The
//! keyboard map and the rules of the tab stop come from
//! `ndekoui_core::composite`.
//!
//! ```ignore
//! use ndekoui_leptos::composite::{use_composite, use_composite_item};
//!
//! // In the root's component, which hands the composite to its items, for
//! // example through a context:
//! let composite = use_composite(options);
//! view! { <div on:keydown=move |event| composite.key_down(&event)>{children()}</div> }
//!
//! // In each item's component:
//! let node = NodeRef::<html::Button>::new();
//! let item = use_composite_item(composite, node, disabled, active);
//! view! {
//!     <button
//!         node_ref=node
//!         tabindex=move || item.tab_index()
//!         on:focus=move |_| item.take_tab_stop()
//!     >
//!         "Bold"
//!     </button>
//! }
//! ```
//!
//! An item joins its composite once the page has its element, so the server
//! render gives every item `tabindex="-1"`, as Base UI's does. The items keep
//! the page's order, whatever order they join in.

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

/// The number of the next item.
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// An item that has joined its composite.
#[derive(Clone)]
struct Entry {
    number: u64,
    element: HtmlElement,
    flags: ItemFlags,
}

impl Entry {
    /// What the rules of the composite read of the item, now.
    fn state(&self) -> ItemState {
        let disabled = self.flags.disabled.get_untracked();
        let active = self.flags.active.get_untracked();
        ItemState { disabled, active }
    }
}

/// What an item tells its composite: whether it is disabled, and whether it
/// is the group's chosen one.
#[derive(Clone, Copy)]
struct ItemFlags {
    disabled: Signal<bool>,
    active: Signal<bool>,
}

/// A group of items that share one tab stop: its items in page order, and
/// the one that holds the tab stop.
#[derive(Clone, Copy)]
pub struct Composite {
    options: Signal<CompositeOptions>,
    entries: RwSignal<Vec<Entry>, LocalStorage>,
    highlighted: RwSignal<usize>,
    /// The item that holds the tab stop, which keeps it when items before
    /// it come or go, as Base UI keeps the highlighted element.
    highlighted_number: StoredValue<Option<u64>>,
    /// Whether the tab stop has taken its first place.
    has_first_place: StoredValue<bool>,
}

impl Composite {
    /// Give it the root's `keydown` event. An arrow key along the
    /// composite, Home or End moves the tab stop to the next enabled item
    /// and focuses it, as Base UI does: the key's default action and its
    /// propagation stop then. Other keys go on.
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
        // Base UI focuses the item in a microtask, once a focus manager has
        // given the focus back.
        queue_microtask(move || {
            focus(element);
        });
    }

    /// Where the item `number` stands among the items, once it has joined.
    fn position_of(self, number: u64) -> Option<usize> {
        self.entries
            .with(|entries| entries.iter().position(|entry| entry.number == number))
    }

    /// `position_of`, read without tracking.
    fn position_of_untracked(self, number: u64) -> Option<usize> {
        self.entries
            .with_untracked(|entries| entries.iter().position(|entry| entry.number == number))
    }

    /// What the rules of the composite read of each item, in page order.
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

    /// Gives the tab stop to the item at `position`.
    fn highlight(self, position: usize) {
        let number = self.number_at(position);
        self.highlighted_number.set_value(number);
        let current = self.highlighted.get_untracked();
        let has_moved = current != position;
        if has_moved {
            self.highlighted.set(position);
        }
    }

    /// Adds the item, or takes its new element, and keeps the page order.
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

    /// Places the tab stop as Base UI does once its items change: the first
    /// time on the first enabled item, then on the item that held it,
    /// wherever that item now stands.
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

/// Starts a composite, once per group, with the options of its keyboard
/// map. Hand it to the items, which join it with `use_composite_item`.
pub fn use_composite(options: impl Into<Signal<CompositeOptions>>) -> Composite {
    let composite = Composite {
        options: options.into(),
        entries: RwSignal::new_local(Vec::new()),
        highlighted: RwSignal::new(0),
        highlighted_number: StoredValue::new(None),
        has_first_place: StoredValue::new(false),
    };
    // Effects run after mount, and never on the server. The items that
    // join in one tick change the list once.
    Effect::new(move |_| {
        composite.entries.track();
        composite.follow_items();
    });
    composite
}

/// An item of a composite.
#[derive(Clone, Copy)]
pub struct CompositeItem {
    composite: Composite,
    number: u64,
}

impl CompositeItem {
    /// The item's `tabindex`: 0 while it holds the tab stop, -1 otherwise
    /// and before it joins.
    pub fn tab_index(self) -> i32 {
        let position = self.composite.position_of(self.number);
        let highlighted = self.composite.highlighted.get();
        let is_highlighted = position == Some(highlighted);
        item_tab_index(is_highlighted)
    }

    /// Give it the item's `focus` event: the item takes the tab stop.
    pub fn take_tab_stop(self) {
        let position = self.composite.position_of_untracked(self.number);
        let Some(position) = position else {
            return;
        };
        self.composite.highlight(position);
    }
}

/// Joins `composite` with the element `node` loads, once the page has it,
/// and leaves it when the item goes away. A `disabled` item keeps no tab
/// stop and the keys skip it. The `active` item, such as the selected tab or
/// the checked radio, takes the tab stop first, as Base UI's
/// `data-composite-item-active` item does.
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
    // Effects run after mount, and never on the server.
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

/// The modifier keys of a key event, as `getModifierState` reads them.
fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    Modifiers {
        shift: event.shift_key(),
        control: event.ctrl_key(),
        alt: event.alt_key(),
        meta: event.meta_key(),
    }
}

/// The order of two nodes in the page.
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
