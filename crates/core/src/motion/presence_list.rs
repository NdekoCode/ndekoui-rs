//! Keyed presences: the rows of a list that enter and leave, as motion's
//! `AnimatePresence initial={false}` plays a list of keyed `motion`
//! elements. `PresenceListState` keeps the rows to draw: the items in their
//! order, and the rows whose key has gone, each right after the row it
//! followed, until every one of them has left. Each row plays its own
//! presence, from `PresenceState::first_in_list`. In a list that pops its
//! leaving rows out of the flow, as `mode='popLayout'` does, each leaving
//! row also keeps the `PopBox` it is pinned to.

use super::pop::PopBox;

/// How a list's leaving rows share the page with the others, as motion's
/// `AnimatePresence` `mode` sets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresenceMode {
    /// A leaving row keeps its place in the flow until it has left, as
    /// motion's default `sync` mode.
    Sync,
    /// A leaving row leaves the flow at once, pinned where it stood, so the
    /// rows after it take its place, as motion's `popLayout` mode.
    PopLayout,
}

/// One row of a list.
#[derive(Clone, Debug, PartialEq)]
pub struct PresenceListEntry<K, T> {
    pub key: K,
    /// The row's number in its list, kept while the row is drawn, so a
    /// flavour can find its element in the page.
    pub id: u64,
    /// The item the row draws: the latest while its key is in the list, the
    /// last one while it leaves.
    pub item: T,
    /// Whether its key is in the list's items.
    pub is_present: bool,
    /// Whether the row was in the list's first render: it then starts at
    /// rest, as with `initial={false}`.
    pub starts_at_rest: bool,
    /// Whether its row has left. It stays at its exit look until every
    /// leaving row has left.
    pub has_left: bool,
    /// Where the row is pinned while it leaves, in a list that pops its
    /// leaving rows out of the flow.
    pub pin: Option<PopBox>,
}

/// The rows a keyed list draws.
#[derive(Clone, Debug, PartialEq)]
pub struct PresenceListState<K, T> {
    entries: Vec<PresenceListEntry<K, T>>,
    /// The number the next new row takes.
    next_id: u64,
}

impl<K, T> PresenceListState<K, T>
where
    K: Clone + PartialEq,
    T: Clone,
{
    /// The rows on the first render: every item, at rest. Each key appears
    /// once.
    pub fn first(items: Vec<(K, T)>) -> Self {
        let mut entries = Vec::new();
        let mut next_id = 0;
        for (key, item) in items {
            let entry = PresenceListEntry {
                key,
                id: next_id,
                item,
                is_present: true,
                starts_at_rest: true,
                has_left: false,
                pin: None,
            };
            entries.push(entry);
            next_id += 1;
        }
        Self { entries, next_id }
    }

    /// The rows to draw, in order.
    pub fn entries(&self) -> &[PresenceListEntry<K, T>] {
        &self.entries
    }

    /// Whether `key` is in the list's items.
    pub fn is_present(&self, key: &K) -> bool {
        let entry = self.entry(key);
        entry.is_some_and(|entry| entry.is_present)
    }

    /// Where the row of `key` is pinned while it leaves.
    pub fn pin_of(&self, key: &K) -> Option<PopBox> {
        let entry = self.entry(key)?;
        entry.pin
    }

    /// The keys whose rows would start leaving if the list took `items`:
    /// the ones a list that pops its rows measures before the page changes.
    pub fn leaving_after(&self, items: &[(K, T)]) -> Vec<K> {
        let mut leaving = Vec::new();
        for entry in &self.entries {
            let is_kept = items.iter().any(|(key, _)| *key == entry.key);
            let starts_leaving = entry.is_present && !is_kept;
            if starts_leaving {
                leaving.push(entry.key.clone());
            }
        }
        leaving
    }

    /// Pins the leaving row of `key` to `pin`. A row whose key is in the
    /// list stays in the flow.
    pub fn pin(&mut self, key: &K, pin: PopBox) {
        let entry = self.entries.iter_mut().find(|entry| entry.key == *key);
        let Some(entry) = entry else {
            return;
        };
        if entry.is_present {
            return;
        }
        entry.pin = Some(pin);
    }

    /// The rows once the items change, as motion 14.9.1 orders them: the
    /// items in their new order, and each row whose key has gone right
    /// after the row it followed, leaving. A key that comes back while its
    /// row leaves keeps that row, which returns.
    pub fn sync(&mut self, items: Vec<(K, T)>) {
        let present_keys = keys_of(&items);
        let mut next = self.present_entries(items);
        let mut insertion_index = 0;
        let mut leaving_count = 0;
        for entry in &self.entries {
            let present_index = index_of(&present_keys, &entry.key);
            let Some(present_index) = present_index else {
                let leaving = gone(entry);
                next.insert(insertion_index, leaving);
                insertion_index += 1;
                leaving_count += 1;
                continue;
            };
            insertion_index = present_index + leaving_count + 1;
        }
        self.entries = next;
        self.drop_left();
    }

    /// The rows once the row of `key` has left. When no row is leaving any
    /// more, the rows that have left all go at once. A row whose key came
    /// back meanwhile stays.
    pub fn left(&mut self, key: &K) {
        let entry = self.entries.iter_mut().find(|entry| entry.key == *key);
        let Some(entry) = entry else {
            return;
        };
        if entry.is_present {
            return;
        }
        entry.has_left = true;
        self.drop_left();
    }

    /// A row for each item: a drawn row keeps its number and how it
    /// started, and a new row takes the next number and appears.
    fn present_entries(&mut self, items: Vec<(K, T)>) -> Vec<PresenceListEntry<K, T>> {
        let mut entries = Vec::new();
        for (key, item) in items {
            let starts_at_rest = self.started_at_rest(&key);
            let id = self.id_for(&key);
            let entry = PresenceListEntry {
                key,
                id,
                item,
                is_present: true,
                starts_at_rest,
                has_left: false,
                pin: None,
            };
            entries.push(entry);
        }
        entries
    }

    fn entry(&self, key: &K) -> Option<&PresenceListEntry<K, T>> {
        self.entries.iter().find(|entry| entry.key == *key)
    }

    /// A row kept from the last render keeps its number; a new row takes
    /// the next one.
    fn id_for(&mut self, key: &K) -> u64 {
        let entry = self.entry(key);
        if let Some(entry) = entry {
            return entry.id;
        }
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// A row kept from the last render keeps how it started; a new row
    /// appears.
    fn started_at_rest(&self, key: &K) -> bool {
        let entry = self.entry(key);
        entry.is_some_and(|entry| entry.starts_at_rest)
    }

    fn drop_left(&mut self) {
        let is_still_leaving = self.entries.iter().any(is_leaving);
        if is_still_leaving {
            return;
        }
        self.entries.retain(|entry| entry.is_present);
    }
}

/// A row whose key has gone from the items.
fn gone<K: Clone, T: Clone>(entry: &PresenceListEntry<K, T>) -> PresenceListEntry<K, T> {
    PresenceListEntry {
        is_present: false,
        ..entry.clone()
    }
}

fn is_leaving<K, T>(entry: &PresenceListEntry<K, T>) -> bool {
    let has_gone = !entry.is_present;
    let is_moving = !entry.has_left;
    has_gone && is_moving
}

fn keys_of<K: Clone, T>(items: &[(K, T)]) -> Vec<K> {
    let mut keys = Vec::new();
    for (key, _) in items {
        keys.push(key.clone());
    }
    keys
}

fn index_of<K: PartialEq>(keys: &[K], key: &K) -> Option<usize> {
    keys.iter().position(|candidate| candidate == key)
}
