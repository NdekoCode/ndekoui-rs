//! The keyed list part for Dioxus: the rows of a list that enter and leave,
//! as motion's `AnimatePresence initial={false}` plays keyed `motion`
//! elements. `use_presence_list` keeps the rows to draw, the leaving ones
//! included, and each row's component plays its own presence with
//! `use_row_presence`.
//!
//! ```ignore
//! let list = use_presence_list(&entries, |entry: &Entry| entry.id);
//! rsx! {
//!     ul {
//!         for row in list.rows() {
//!             EntryRow {
//!                 key: "{row.key}",
//!                 entry: row.item,
//!                 presence: row.presence,
//!             }
//!         }
//!     }
//! }
//!
//! #[component]
//! fn EntryRow(entry: Entry, presence: PresenceRow) -> Element {
//!     let reduce = use_prefers_reduced_motion();
//!     let presence = use_row_presence(presence, row_presence_of(reduce()));
//!     rsx! {
//!         li {
//!             class: "overflow-hidden",
//!             style: presence.style(),
//!             onmounted: move |event| presence.on_mounted(event),
//!             "{entry.label}"
//!         }
//!     }
//! }
//! ```
//!
//! The list follows its items while it renders, as motion does, so a row
//! whose key goes starts leaving in that same render.

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::motion::{PresenceListEntry, PresenceListState};

use super::presence::{OnLeft, PresenceRow};

/// A row to draw: its key, its item and what its presence needs.
#[derive(Clone, PartialEq)]
pub struct PresenceItem<K, T> {
    pub key: K,
    /// The latest item while its key is in the list, the last one while
    /// the row leaves.
    pub item: T,
    /// What the row's component gives `use_row_presence`.
    pub presence: PresenceRow,
}

/// The rows of a keyed list.
pub struct PresenceList<K: 'static, T: 'static> {
    state: CopyValue<PresenceListState<K, T>>,
    /// Counts the times rows went, so the list draws again.
    departures: Signal<u64>,
}

impl<K: 'static, T: 'static> Clone for PresenceList<K, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K: 'static, T: 'static> Copy for PresenceList<K, T> {}

impl<K, T> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    /// The rows to draw, in order, the leaving ones included: draw each
    /// with `key: "{row.key}"`.
    pub fn rows(&self) -> Vec<PresenceItem<K, T>> {
        // Reading the count draws the list again once rows have gone.
        let _ = (self.departures)();
        let state = self.state;
        let departures = self.departures;
        state.with_peek(|list| items_of(state, departures, list))
    }
}

/// Keeps the rows of a list of `items`, each known by the key `key_of`
/// gives it. Rows of the first render start at rest, as with
/// `initial={false}`, so the server render and the hydration agree. A row
/// whose key goes stays, right after the row it followed, until it has
/// left; the rows that have left go together once none is leaving.
pub fn use_presence_list<T, K>(items: &[T], key_of: impl Fn(&T) -> K) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let keyed_items = keyed(items, &key_of);
    let mut state = use_hook(|| {
        let first_items = keyed_items.clone();
        let first = PresenceListState::first(first_items);
        CopyValue::new(first)
    });
    let departures = use_signal(|| 0);

    // A `CopyValue` tells no one it changed, so the render moves the rows
    // on without drawing again.
    state.write().sync(keyed_items);
    PresenceList { state, departures }
}

fn keyed<T: Clone, K>(items: &[T], key_of: &impl Fn(&T) -> K) -> Vec<(K, T)> {
    let mut keyed = Vec::new();
    for item in items {
        let key = key_of(item);
        let item = item.clone();
        keyed.push((key, item));
    }
    keyed
}

fn items_of<K, T>(
    state: CopyValue<PresenceListState<K, T>>,
    departures: Signal<u64>,
    list: &PresenceListState<K, T>,
) -> Vec<PresenceItem<K, T>>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let mut items = Vec::new();
    for entry in list.entries() {
        let item = item_of(state, departures, entry);
        items.push(item);
    }
    items
}

fn item_of<K, T>(
    state: CopyValue<PresenceListState<K, T>>,
    departures: Signal<u64>,
    entry: &PresenceListEntry<K, T>,
) -> PresenceItem<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let key = entry.key.clone();
    let on_left: OnLeft = Rc::new(move || leave(state, departures, &key));
    let presence = PresenceRow {
        is_present: entry.is_present,
        starts_at_rest: entry.starts_at_rest,
        on_left,
    };
    PresenceItem {
        key: entry.key.clone(),
        item: entry.item.clone(),
        presence,
    }
}

/// Tells the list that the key's row has left, and draws the list again
/// when rows go.
fn leave<K, T>(state: CopyValue<PresenceListState<K, T>>, departures: Signal<u64>, key: &K)
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let have_rows_gone = drop_left_row(state, key);
    if have_rows_gone {
        count_departure(departures);
    }
}

/// Whether rows went once the key's row has left.
fn drop_left_row<K, T>(mut state: CopyValue<PresenceListState<K, T>>, key: &K) -> bool
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let Ok(mut list) = state.try_write() else {
        // The list went with its component.
        return false;
    };
    let count_before = list.entries().len();
    list.left(key);
    let count_after = list.entries().len();
    count_after != count_before
}

fn count_departure(mut departures: Signal<u64>) {
    let Ok(mut count) = departures.try_write() else {
        return;
    };
    *count += 1;
}
