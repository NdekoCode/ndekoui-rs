//! The keyed list part for Leptos: the rows of a list that enter and leave,
//! as motion's `AnimatePresence initial={false}` plays keyed `motion`
//! elements. `use_presence_list` keeps the rows to draw, the leaving ones
//! included, and each row's component plays its own presence with
//! `use_row_presence`.
//!
//! ```ignore
//! let list = use_presence_list(
//!     entries,
//!     |entry: &Entry| entry.id,
//!     PresenceMode::Sync,
//! );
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
//!
//! With `PresenceMode::PopLayout`, as with `mode='popLayout'`, a leaving
//! row leaves the flow at once: the list measures its element before the
//! page changes and pins it where it stood, so the rows after it take its
//! place while it leaves. The row's element must take `presence.node()`,
//! which marks it so the list finds it; a row the list cannot measure, or
//! an inline one, stays in the flow, as with motion.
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

use std::sync::Arc;

use leptos::prelude::*;
use ndekoui_core::motion::{PopBox, PresenceListEntry, PresenceListState, PresenceMode};

use super::pop::{PopMark, measure, next_list_number, point_of};
use super::presence::{OnLeft, PresenceRow};

/// Makes the rows of a list's first render, at rest or entering:
/// `PresenceListState::first` or `PresenceListState::first_entering`.
type FirstRows<K, T> = fn(Vec<(K, T)>, PresenceMode) -> PresenceListState<K, T>;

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
    /// The list's number when it pops its leaving rows.
    popping: Option<u64>,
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
        let popping = self.popping;
        state.with(|list| items_of(state, popping, list))
    }
}

/// A leaving row pinned where it stood, with the mark that finds it.
struct PinnedRow<K> {
    key: K,
    mark: PopMark,
    pin: PopBox,
}

/// Keeps the rows of a list of `items`, each known by the key `key_of`
/// gives it, its leaving rows sharing the page as `mode` says. Rows of the
/// first render start at rest, as with `initial={false}`, so the server
/// render and the hydration agree. A row whose key goes stays, right after
/// the row it followed, until it has left; the rows that have left go
/// together once none is leaving.
pub fn use_presence_list<T, K>(
    items: impl Into<Signal<Vec<T>>>,
    key_of: impl Fn(&T) -> K + 'static,
    mode: PresenceMode,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let items = items.into();
    presence_list_of(items, key_of, mode, PresenceListState::first)
}

/// Keeps the rows of a list as `use_presence_list` does, except that the
/// rows of the first render enter from their `initial` look, as
/// `AnimatePresence` with `initial` left true. The server render draws them
/// at that look.
pub fn use_entering_presence_list<T, K>(
    items: impl Into<Signal<Vec<T>>>,
    key_of: impl Fn(&T) -> K + 'static,
    mode: PresenceMode,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let items = items.into();
    presence_list_of(items, key_of, mode, PresenceListState::first_entering)
}

/// The list of `items`, whose first state `first_of` gives.
fn presence_list_of<T, K>(
    items: Signal<Vec<T>>,
    key_of: impl Fn(&T) -> K + 'static,
    mode: PresenceMode,
    first_of: FirstRows<K, T>,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let first_items = items.get_untracked();
    let first_keyed = keyed(first_items, &key_of);
    let first = first_of(first_keyed, mode);
    let state = RwSignal::new(first);
    let popping = popping_of(mode);

    // Effects run after mount, and never on the server.
    Effect::new(move |_| follow_items(items, &key_of, state, popping));
    PresenceList { state, popping }
}

/// Swaps one keyed value for the next, as motion's `AnimatePresence
/// mode='popLayout'` swaps one keyed child: the leaving value is pinned
/// where it stood while the new one enters in its place. A value of the
/// first render starts at rest, as with `initial={false}`.
pub fn use_swap<T, K>(
    value: impl Into<Signal<T>>,
    key_of: impl Fn(&T) -> K + 'static,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let value = value.into();
    let items = Signal::derive(move || {
        let current = value.get();
        vec![current]
    });
    use_presence_list(items, key_of, PresenceMode::PopLayout)
}

/// The list's number when it pops its leaving rows, so the marks of two
/// lists stay apart in the page.
fn popping_of(mode: PresenceMode) -> Option<u64> {
    let pops = mode == PresenceMode::PopLayout;
    if !pops {
        return None;
    }
    let number = next_list_number();
    Some(number)
}

/// Moves the rows on when the items change. A list that pops its rows
/// measures the ones that start leaving first, while the page still shows
/// them in the flow, then corrects their pins once the page has changed.
fn follow_items<T, K>(
    items: Signal<Vec<T>>,
    key_of: &impl Fn(&T) -> K,
    state: RwSignal<PresenceListState<K, T>>,
    popping: Option<u64>,
) where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let items = items.get();
    let keyed = keyed(items, key_of);
    let current = state.get_untracked();
    let pins = measured_pins(&current, &keyed, popping);
    let mut next = current;
    next.sync(keyed);
    for pinned in &pins {
        next.pin(&pinned.key, pinned.pin);
    }
    let has_changed = state.with_untracked(|current| *current != next);
    if !has_changed {
        return;
    }
    state.set(next);
    let has_pins = !pins.is_empty();
    if has_pins {
        // Runs once the page shows the pins, before it is painted.
        request_animation_frame(move || correct_pins(state, pins));
    }
}

/// The pins of the rows that start leaving when the list takes `items`.
fn measured_pins<K, T>(
    list: &PresenceListState<K, T>,
    items: &[(K, T)],
    popping: Option<u64>,
) -> Vec<PinnedRow<K>>
where
    K: Clone + PartialEq,
    T: Clone,
{
    let Some(list_number) = popping else {
        return Vec::new();
    };
    let leaving = list.leaving_after(items);
    let mut pins = Vec::new();
    for entry in list.entries() {
        let is_leaving = leaving.contains(&entry.key);
        if !is_leaving {
            continue;
        }
        let mark = PopMark {
            list: list_number,
            row: entry.id,
        };
        let pin = measured_pin(mark);
        let Some(pin) = pin else {
            continue;
        };
        let pinned = PinnedRow {
            key: entry.key.clone(),
            mark,
            pin,
        };
        pins.push(pinned);
    }
    pins
}

fn measured_pin(mark: PopMark) -> Option<PopBox> {
    let element = mark.element()?;
    let measure = measure(&element)?;
    PopBox::of(measure)
}

/// Moves each pin back by as much as popping its row moved it, so the row
/// stays where it stood on screen, as motion corrects its pins.
fn correct_pins<K, T>(state: RwSignal<PresenceListState<K, T>>, pins: Vec<PinnedRow<K>>)
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let Some(mut next) = state.try_get_untracked() else {
        // The list went with its component.
        return;
    };
    for pinned in &pins {
        let corrected = corrected_pin(pinned);
        let Some(corrected) = corrected else {
            continue;
        };
        next.pin(&pinned.key, corrected);
    }
    let has_changed = state.try_with_untracked(|current| *current != next);
    let has_changed = has_changed.unwrap_or(false);
    if has_changed {
        let _ = state.try_set(next);
    }
}

fn corrected_pin<K>(pinned: &PinnedRow<K>) -> Option<PopBox> {
    let element = pinned.mark.element()?;
    let point = point_of(&element);
    let corrected = pinned.pin.moved_back(point);
    Some(corrected)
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
    popping: Option<u64>,
    list: &PresenceListState<K, T>,
) -> Vec<PresenceItem<K, T>>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let mut items = Vec::new();
    for entry in list.entries() {
        let item = item_of(state, popping, entry);
        items.push(item);
    }
    items
}

fn item_of<K, T>(
    state: RwSignal<PresenceListState<K, T>>,
    popping: Option<u64>,
    entry: &PresenceListEntry<K, T>,
) -> PresenceItem<K, T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let is_present = presence_of(state, entry.key.clone());
    let on_left = departure_of(state, entry.key.clone());
    let pin = pin_of(state, entry.key.clone());
    let mark = mark_of(popping, entry.id);
    let presence = PresenceRow {
        is_present,
        starts_at_rest: entry.starts_at_rest,
        on_left,
        pin,
        mark,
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

/// Where the key's row is pinned while it leaves, followed as the list
/// changes. Like `presence_of`, it counts on no owner.
fn pin_of<K, T>(state: RwSignal<PresenceListState<K, T>>, key: K) -> ArcSignal<Option<PopBox>>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    ArcSignal::derive(move || {
        let pin = state.try_with(|list| list.pin_of(&key));
        pin.flatten()
    })
}

/// The mark of a row of a list that pops its leaving rows.
fn mark_of(popping: Option<u64>, row: u64) -> Option<PopMark> {
    let list = popping?;
    let mark = PopMark { list, row };
    Some(mark)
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
