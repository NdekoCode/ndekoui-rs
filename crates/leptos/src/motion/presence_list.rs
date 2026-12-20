use std::sync::Arc;

use leptos::prelude::*;
use ndekoui_core::motion::{PopBox, PresenceListEntry, PresenceListState, PresenceMode};

use super::pop::{PopMark, measure, next_list_number, point_of};
use super::presence::{OnLeft, PresenceRow};

type FirstRows<K, T> = fn(Vec<(K, T)>, PresenceMode) -> PresenceListState<K, T>;

#[derive(Clone)]
pub struct PresenceItem<K, T> {
    pub key: K,
    pub item: T,
    pub presence: PresenceRow,
}

pub struct PresenceList<K, T>
where
    K: Send + Sync + 'static,
    T: Send + Sync + 'static,
{
    state: RwSignal<PresenceListState<K, T>>,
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
    pub fn rows(&self) -> Vec<PresenceItem<K, T>> {
        let state = self.state;
        let popping = self.popping;
        state.with(|list| items_of(state, popping, list))
    }
}

struct PinnedRow<K> {
    key: K,
    mark: PopMark,
    pin: PopBox,
}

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

    Effect::new(move |_| follow_items(items, &key_of, state, popping));
    PresenceList { state, popping }
}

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

fn popping_of(mode: PresenceMode) -> Option<u64> {
    let pops = mode == PresenceMode::PopLayout;
    if !pops {
        return None;
    }
    let number = next_list_number();
    Some(number)
}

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
        request_animation_frame(move || correct_pins(state, pins));
    }
}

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

fn correct_pins<K, T>(state: RwSignal<PresenceListState<K, T>>, pins: Vec<PinnedRow<K>>)
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let Some(mut next) = state.try_get_untracked() else {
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

fn mark_of(popping: Option<u64>, row: u64) -> Option<PopMark> {
    let list = popping?;
    let mark = PopMark { list, row };
    Some(mark)
}

fn departure_of<K, T>(state: RwSignal<PresenceListState<K, T>>, key: K) -> OnLeft
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    Arc::new(move || {
        let _ = state.try_update(|list| list.left(&key));
    })
}
