//! The keyed list part for Leptos: the rows of a list that enter and leave,
//! as motion's `AnimatePresence initial={false}` plays keyed `motion`
//! elements. `use_presence_list` keeps the rows to draw, the leaving ones
//! included, and each row's component plays its own presence with
//! `use_row_presence`.
//!
//! ```ignore
//! let list = use_presence_list(entries, |entry: &Entry| entry.id);
//! view! {
//!     <ul>
//!         <For each=move || list.rows() key=|row| row.key let:row>
//!             <EntryRow entry=row.item presence=row.presence />
//!         </For>
//!     </ul>
//! }
//!
//! #[component]
//! fn EntryRow(entry: Entry, presence: PresenceRow) -> impl IntoView {
//!     let reduce = use_prefers_reduced_motion();
//!     let motion = Signal::derive(move || row_presence_of(reduce.get()));
//!     let presence = use_row_presence(presence, motion);
//!     view! {
//!         <li
//!             class="overflow-hidden"
//!             style=move || presence.style()
//!             node_ref=presence.node()
//!         >
//!             {entry.label}
//!         </li>
//!     }
//! }
//! ```

use std::sync::Arc;

use leptos::prelude::*;
use ndekoui_core::motion::{PresenceListEntry, PresenceListState};

use super::presence::{OnLeft, PresenceRow};

/// A row to draw: its key, its item and what its presence needs.
#[derive(Clone)]
pub struct PresenceItem<K, T> {
    pub key: K,
    /// The latest item while its key is in the list, the last one while
    /// the row leaves.
    pub item: T,
    /// What the row's component gives `use_row_presence`.
    pub presence: PresenceRow,
}

/// The rows of a keyed list.
pub struct PresenceList<K, T>
where
    K: Send + Sync + 'static,
    T: Send + Sync + 'static,
{
    state: RwSignal<PresenceListState<K, T>>,
}

impl<K, T> Clone for PresenceList<K, T>
where
    K: Send + Sync + 'static,
    T: Send + Sync + 'static,
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<K, T> Copy for PresenceList<K, T>
where
    K: Send + Sync + 'static,
    T: Send + Sync + 'static,
{
}

impl<K, T> PresenceList<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    /// The rows to draw, in order, the leaving ones included: give them to
    /// a `For` keyed by `key`.
    pub fn rows(&self) -> Vec<PresenceItem<K, T>> {
        let state = self.state;
        state.with(|list| items_of(state, list))
    }
}

/// Keeps the rows of a list of `items`, each known by the key `key_of`
/// gives it. Rows of the first render start at rest, as with
/// `initial={false}`, so the server render and the hydration agree. A row
/// whose key goes stays, right after the row it followed, until it has
/// left; the rows that have left go together once none is leaving.
pub fn use_presence_list<T, K>(
    items: impl Into<Signal<Vec<T>>>,
    key_of: impl Fn(&T) -> K + 'static,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let items = items.into();
    let first_items = items.get_untracked();
    let first_keyed = keyed(first_items, &key_of);
    let first = PresenceListState::first(first_keyed);
    let state = RwSignal::new(first);

    // Effects run after mount, and never on the server.
    Effect::new(move |_| follow_items(items, &key_of, state));
    PresenceList { state }
}

/// Moves the rows on when the items change.
fn follow_items<T, K>(
    items: Signal<Vec<T>>,
    key_of: &impl Fn(&T) -> K,
    state: RwSignal<PresenceListState<K, T>>,
) where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let items = items.get();
    let keyed = keyed(items, key_of);
    let mut next = state.get_untracked();
    next.sync(keyed);
    let has_changed = state.with_untracked(|current| *current != next);
    if has_changed {
        state.set(next);
    }
}

fn keyed<T, K>(items: Vec<T>, key_of: &impl Fn(&T) -> K) -> Vec<(K, T)> {
    let mut keyed = Vec::new();
    for item in items {
        let key = key_of(&item);
        keyed.push((key, item));
    }
    keyed
}

fn items_of<K, T>(
    state: RwSignal<PresenceListState<K, T>>,
    list: &PresenceListState<K, T>,
) -> Vec<PresenceItem<K, T>>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let mut items = Vec::new();
    for entry in list.entries() {
        let item = item_of(state, entry);
        items.push(item);
    }
    items
}

fn item_of<K, T>(
    state: RwSignal<PresenceListState<K, T>>,
    entry: &PresenceListEntry<K, T>,
) -> PresenceItem<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let is_present = presence_of(state, entry.key.clone());
    let on_left = departure_of(state, entry.key.clone());
    let presence = PresenceRow {
        is_present,
        starts_at_rest: entry.starts_at_rest,
        on_left,
    };
    PresenceItem {
        key: entry.key.clone(),
        item: entry.item.clone(),
        presence,
    }
}

/// Whether the key's row is in the list, followed as the list changes. It
/// counts on no owner, so the row it reaches may outlive this render.
fn presence_of<K, T>(state: RwSignal<PresenceListState<K, T>>, key: K) -> ArcSignal<bool>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    ArcSignal::derive(move || {
        let is_present = state.try_with(|list| list.is_present(&key));
        is_present.unwrap_or(false)
    })
}

/// Tells the list that the key's row has left.
fn departure_of<K, T>(state: RwSignal<PresenceListState<K, T>>, key: K) -> OnLeft
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    Arc::new(move || {
        let _ = state.try_update(|list| list.left(&key));
    })
}
