use std::rc::Rc;

use gpui::{App, Window};
use ndekoui_core::motion::{PresenceListEntry, PresenceListState, PresenceMode};

use super::presence::{OnLeft, PresenceRow};
use crate::state::{CopyValue, use_hook};

type FirstRows<K, T> = fn(Vec<(K, T)>, PresenceMode) -> PresenceListState<K, T>;

#[derive(Clone, PartialEq)]
pub struct PresenceItem<K, T> {
    pub key: K,
    pub item: T,
    pub presence: PresenceRow,
}

pub struct PresenceList<K: 'static, T: 'static> {
    state: CopyValue<PresenceListState<K, T>>,
    pops: bool,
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
    /// The rows to draw, those that leave included. Each one takes `.key(row.key)`.
    pub fn rows(&self) -> Vec<PresenceItem<K, T>> {
        let list = self.state.peek();
        let mut rows = Vec::new();
        for entry in list.entries() {
            let row = self.item_of(entry);
            rows.push(row);
        }
        rows
    }

    fn item_of(&self, entry: &PresenceListEntry<K, T>) -> PresenceItem<K, T> {
        let state = self.state;
        let key = entry.key.clone();
        let on_left: OnLeft = Rc::new(move || leave(state, &key));
        let presence = PresenceRow {
            is_present: entry.is_present,
            starts_at_rest: entry.starts_at_rest,
            on_left,
            pops: self.pops,
        };
        PresenceItem {
            key: entry.key.clone(),
            item: entry.item.clone(),
            presence,
        }
    }
}

/// The rows present on the first draw are at rest, the next ones enter.
#[track_caller]
pub fn use_presence_list<T, K>(
    window: &mut Window,
    cx: &mut App,
    items: &[T],
    key_of: impl Fn(&T) -> K,
    mode: PresenceMode,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    presence_list_of(window, cx, items, key_of, mode, PresenceListState::first)
}

/// As `use_presence_list`, and the first rows enter too.
#[track_caller]
pub fn use_entering_presence_list<T, K>(
    window: &mut Window,
    cx: &mut App,
    items: &[T],
    key_of: impl Fn(&T) -> K,
    mode: PresenceMode,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let first_of = PresenceListState::first_entering;
    presence_list_of(window, cx, items, key_of, mode, first_of)
}

/// One value in place of another: the old one leaves over the new one.
#[track_caller]
pub fn use_swap<T, K>(
    window: &mut Window,
    cx: &mut App,
    value: &T,
    key_of: impl Fn(&T) -> K,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let items = std::slice::from_ref(value);
    use_presence_list(window, cx, items, key_of, PresenceMode::PopLayout)
}

#[track_caller]
fn presence_list_of<T, K>(
    window: &mut Window,
    cx: &mut App,
    items: &[T],
    key_of: impl Fn(&T) -> K,
    mode: PresenceMode,
    first_of: FirstRows<K, T>,
) -> PresenceList<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let keyed: Vec<(K, T)> = items
        .iter()
        .map(|item| (key_of(item), item.clone()))
        .collect();
    let state = use_hook(window, cx, || {
        let first = first_of(keyed.clone(), mode);
        CopyValue::new(first)
    });
    state.write().sync(keyed);
    PresenceList {
        state,
        pops: mode == PresenceMode::PopLayout,
    }
}

/// Called while the row is drawn: the next draw goes without it.
fn leave<K, T>(state: CopyValue<PresenceListState<K, T>>, key: &K)
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    if let Ok(mut list) = state.try_write() {
        list.left(key);
    }
}
