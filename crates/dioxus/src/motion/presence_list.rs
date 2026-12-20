use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::motion::{PresenceListEntry, PresenceListState, PresenceMode};

use super::pop::{PopMark, next_list_number};
use super::presence::{OnLeft, PresenceRow};

type FirstRows<K, T> = fn(Vec<(K, T)>, PresenceMode) -> PresenceListState<K, T>;

#[derive(Clone, PartialEq)]
pub struct PresenceItem<K, T> {
    pub key: K,
    pub item: T,
    pub presence: PresenceRow,
}

pub struct PresenceList<K: 'static, T: 'static> {
    state: CopyValue<PresenceListState<K, T>>,
    departures: Signal<u64>,
    popping: Option<u64>,
}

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
    pub fn rows(&self) -> Vec<PresenceItem<K, T>> {
        let _ = (self.departures)();
        let state = self.state;
        let departures = self.departures;
        let popping = self.popping;
        state.with_peek(|list| items_of(state, departures, popping, list))
    }
}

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

    if let Some(popping) = popping {
        pop_leaving_rows(state, &keyed_items, popping);
    }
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

fn mark_of(popping: Option<u64>, row: u64) -> Option<PopMark> {
    let list = popping?;
    let mark = PopMark { list, row };
    Some(mark)
}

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

fn drop_left_row<K, T>(mut state: CopyValue<PresenceListState<K, T>>, key: &K) -> bool
where
    K: Clone + PartialEq + 'static,
    T: Clone + 'static,
{
    let Ok(mut list) = state.try_write() else {
        return false;
    };
    let rows_before = row_numbers(&list);
    list.left(key);
    let rows_after = row_numbers(&list);
    rows_after != rows_before
}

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
