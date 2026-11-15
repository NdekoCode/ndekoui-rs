//! The keyed list part for Dioxus: the rows of a list that enter and leave,
//! as motion's `AnimatePresence initial={false}` plays keyed `motion`
//! elements. `use_presence_list` keeps the rows to draw, the leaving ones
//! included, and each row's component plays its own presence with
//! `use_row_presence`.
//!
//! ```ignore
//! let list = use_presence_list(
//!     &entries,
//!     |entry: &Entry| entry.id,
//!     PresenceMode::Sync,
//! );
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
//!             "data-ndekoui-presence": presence.mark(),
//!             onmounted: move |event| presence.on_mounted(event),
//!             "{entry.label}"
//!         }
//!     }
//! }
//! ```
//!
//! The list follows its items while it renders, as motion does, so a row
//! whose key goes starts leaving in that same render.
//!
//! With `PresenceMode::PopLayout`, as with `mode='popLayout'`, a leaving
//! row leaves the flow at once, pinned where it stood, so the rows after it
//! take its place while it leaves. Its element must also write
//! `"data-ndekoui-pop": presence.pop_id()`, so the list finds it in the
//! page; a row the list cannot find, or an inline one, stays in the flow,
//! as with motion. The list takes its mode on its first render.
//!
//! `use_swap` is the list of one keyed value that most `popLayout` blocks
//! play, such as a copy icon that turns into a check: the old value pops
//! out while the new one enters in its place. Draw its rows as above.
//!
//! With `PresenceMode::Wait`, as with `mode='wait'`, the leaving rows are
//! drawn alone until they have all left, then the items enter. It suits one
//! keyed value at a time, such as a word that rolls into the next.
//! `use_entering_presence_list` is the same list whose first rows enter
//! from their `initial` look, as with `initial` left true.

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::motion::{PresenceListEntry, PresenceListState, PresenceMode};

use super::pop::{PopMark, next_list_number};
use super::presence::{OnLeft, PresenceRow};

/// Makes the rows of a list's first render, at rest or entering:
/// `PresenceListState::first` or `PresenceListState::first_entering`.
type FirstRows<K, T> = fn(Vec<(K, T)>, PresenceMode) -> PresenceListState<K, T>;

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
    /// The list's number when it pops its leaving rows.
    popping: Option<u64>,
}

/// What a list that pops its leaving rows keeps: its number, and the rows
/// it has pinned out of the flow.
#[derive(Clone, Copy)]
struct Popping {
    list: u64,
    popped: CopyValue<Vec<u64>>,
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
        let popping = self.popping;
        state.with_peek(|list| items_of(state, departures, popping, list))
    }
}

/// Keeps the rows of a list of `items`, each known by the key `key_of`
/// gives it, its leaving rows sharing the page as `mode` says. Rows of the
/// first render start at rest, as with `initial={false}`, so the server
/// render and the hydration agree. A row whose key goes stays, right after
/// the row it followed, until it has left; the rows that have left go
/// together once none is leaving.
pub fn use_presence_list<T, K>(
    items: &[T],
    key_of: impl Fn(&T) -> K,
    mode: PresenceMode,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    presence_list_of(items, key_of, mode, PresenceListState::first)
}

/// Keeps the rows of a list as `use_presence_list` does, except that the
/// rows of the first render enter from their `initial` look, as
/// `AnimatePresence` with `initial` left true. The server render draws them
/// at that look.
pub fn use_entering_presence_list<T, K>(
    items: &[T],
    key_of: impl Fn(&T) -> K,
    mode: PresenceMode,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    presence_list_of(items, key_of, mode, PresenceListState::first_entering)
}

/// The list of `items`, whose first state `first_of` gives.
fn presence_list_of<T, K>(
    items: &[T],
    key_of: impl Fn(&T) -> K,
    mode: PresenceMode,
    first_of: FirstRows<K, T>,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let keyed_items = keyed(items, &key_of);
    let mut state = use_hook(|| {
        let first_items = keyed_items.clone();
        let first = first_of(first_items, mode);
        CopyValue::new(first)
    });
    let departures = use_signal(|| 0);
    let popping = use_hook(|| popping_of(mode));

    // The page still shows the rows that start leaving where they stand.
    if let Some(popping) = popping {
        pop_leaving_rows(state, &keyed_items, popping);
    }
    // A `CopyValue` tells no one it changed, so the render moves the rows
    // on without drawing again.
    state.write().sync(keyed_items);
    if let Some(popping) = popping {
        pop_back_rows(state, popping);
    }
    let list_number = popping.map(|popping| popping.list);
    PresenceList {
        state,
        departures,
        popping: list_number,
    }
}

/// Swaps one keyed value for the next, as motion's `AnimatePresence
/// mode='popLayout'` swaps one keyed child: the leaving value is pinned
/// where it stood while the new one enters in its place. A value of the
/// first render starts at rest, as with `initial={false}`.
pub fn use_swap<T, K>(value: &T, key_of: impl Fn(&T) -> K) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let items = std::slice::from_ref(value);
    use_presence_list(items, key_of, PresenceMode::PopLayout)
}

fn popping_of(mode: PresenceMode) -> Option<Popping> {
    let pops = mode == PresenceMode::PopLayout;
    if !pops {
        return None;
    }
    let list = next_list_number();
    let popped = CopyValue::new(Vec::new());
    let popping = Popping { list, popped };
    Some(popping)
}

/// Pins each row that starts leaving when the list takes `items`.
fn pop_leaving_rows<K, T>(
    state: CopyValue<PresenceListState<K, T>>,
    items: &[(K, T)],
    popping: Popping,
) where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let leaving = state.with_peek(|list| leaving_rows_of(list, items));
    let mut popped = popping.popped;
    for row in leaving {
        let mark = PopMark {
            list: popping.list,
            row,
        };
        mark.pop_out();
        popped.write().push(row);
    }
}

/// The numbers of the rows that start leaving when the list takes `items`.
fn leaving_rows_of<K, T>(list: &PresenceListState<K, T>, items: &[(K, T)]) -> Vec<u64>
where
    K: Clone + PartialEq,
    T: Clone,
{
    let leaving = list.leaving_after(items);
    let mut rows = Vec::new();
    for entry in list.entries() {
        let is_leaving = leaving.contains(&entry.key);
        if is_leaving {
            rows.push(entry.id);
        }
    }
    rows
}

/// Puts back in the flow each pinned row whose key came back, and forgets
/// the pins of the rows that have gone. The render takes the rows that
/// have gone out of the page right after.
fn pop_back_rows<K, T>(state: CopyValue<PresenceListState<K, T>>, popping: Popping)
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let mut popped = popping.popped;
    let pinned = popped.with_peek(Vec::clone);
    let mut still_pinned = Vec::new();
    for row in pinned {
        let is_leaving = state.with_peek(|list| is_leaving_row(list, row));
        if is_leaving {
            still_pinned.push(row);
            continue;
        }
        let mark = PopMark {
            list: popping.list,
            row,
        };
        mark.pop_back();
    }
    popped.set(still_pinned);
}

/// Whether the list still draws the row numbered `row`, leaving.
fn is_leaving_row<K, T>(list: &PresenceListState<K, T>, row: u64) -> bool
where
    K: Clone + PartialEq,
    T: Clone,
{
    let entries = list.entries();
    let entry = entries.iter().find(|entry| entry.id == row);
    entry.is_some_and(|entry| !entry.is_present)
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
    popping: Option<u64>,
    list: &PresenceListState<K, T>,
) -> Vec<PresenceItem<K, T>>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let mut items = Vec::new();
    for entry in list.entries() {
        let item = item_of(state, departures, popping, entry);
        items.push(item);
    }
    items
}

fn item_of<K, T>(
    state: CopyValue<PresenceListState<K, T>>,
    departures: Signal<u64>,
    popping: Option<u64>,
    entry: &PresenceListEntry<K, T>,
) -> PresenceItem<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let key = entry.key.clone();
    let on_left: OnLeft = Rc::new(move || leave(state, departures, &key));
    let mark = mark_of(popping, entry.id);
    let presence = PresenceRow {
        is_present: entry.is_present,
        starts_at_rest: entry.starts_at_rest,
        on_left,
        mark,
    };
    PresenceItem {
        key: entry.key.clone(),
        item: entry.item.clone(),
        presence,
    }
}

/// The mark of a row of a list that pops its leaving rows.
fn mark_of(popping: Option<u64>, row: u64) -> Option<PopMark> {
    let list = popping?;
    let mark = PopMark { list, row };
    Some(mark)
}

/// Tells the list that the key's row has left, and draws the list again
/// when the rows it draws change.
fn leave<K, T>(state: CopyValue<PresenceListState<K, T>>, departures: Signal<u64>, key: &K)
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let have_rows_changed = drop_left_row(state, key);
    if have_rows_changed {
        count_departure(departures);
    }
}

/// Whether the rows the list draws changed once the key's row has left.
fn drop_left_row<K, T>(mut state: CopyValue<PresenceListState<K, T>>, key: &K) -> bool
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let Ok(mut list) = state.try_write() else {
        // The list went with its component.
        return false;
    };
    let rows_before = row_numbers(&list);
    list.left(key);
    let rows_after = row_numbers(&list);
    rows_after != rows_before
}

/// The numbers of the rows the list draws, in order.
fn row_numbers<K, T>(list: &PresenceListState<K, T>) -> Vec<u64>
where
    K: Clone + PartialEq,
    T: Clone,
{
    let mut numbers = Vec::new();
    for entry in list.entries() {
        numbers.push(entry.id);
    }
    numbers
}

fn count_departure(mut departures: Signal<u64>) {
    let Ok(mut count) = departures.try_write() else {
        return;
    };
    *count += 1;
}
