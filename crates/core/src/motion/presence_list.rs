use super::pop::PopBox;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresenceMode {
    Sync,
    PopLayout,
    Wait,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PresenceListEntry<K, T> {
    pub key: K,
    pub id: u64,
    pub item: T,
    pub is_present: bool,
    pub starts_at_rest: bool,
    pub has_left: bool,
    pub pin: Option<PopBox>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PresenceListState<K, T> {
    entries: Vec<PresenceListEntry<K, T>>,
    next_id: u64,
    mode: PresenceMode,
    waiting: Option<Vec<(K, T)>>,
}

impl<K, T> PresenceListState<K, T>
where
    K: Clone + PartialEq,
    T: Clone,
{
    pub fn first(items: Vec<(K, T)>, mode: PresenceMode) -> Self {
        Self::first_with(items, mode, true)
    }

    pub fn first_entering(items: Vec<(K, T)>, mode: PresenceMode) -> Self {
        Self::first_with(items, mode, false)
    }

    fn first_with(items: Vec<(K, T)>, mode: PresenceMode, starts_at_rest: bool) -> Self {
        let mut entries = Vec::new();
        let mut next_id = 0;
        for (key, item) in items {
            let entry = PresenceListEntry {
                key,
                id: next_id,
                item,
                is_present: true,
                starts_at_rest,
                has_left: false,
                pin: None,
            };
            entries.push(entry);
            next_id += 1;
        }
        Self {
            entries,
            next_id,
            mode,
            waiting: None,
        }
    }

    pub fn entries(&self) -> &[PresenceListEntry<K, T>] {
        &self.entries
    }

    pub fn is_present(&self, key: &K) -> bool {
        let entry = self.entry(key);
        entry.is_some_and(|entry| entry.is_present)
    }

    pub fn pin_of(&self, key: &K) -> Option<PopBox> {
        let entry = self.entry(key)?;
        entry.pin
    }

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

    pub fn sync(&mut self, items: Vec<(K, T)>) {
        let waits = self.mode == PresenceMode::Wait;
        if waits {
            self.sync_waiting(items);
            return;
        }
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

    pub fn left(&mut self, key: &K) {
        let entry = self.entries.iter_mut().find(|entry| entry.key == *key);
        let Some(entry) = entry else {
            return;
        };
        if entry.is_present {
            return;
        }
        entry.has_left = true;
        let waits = self.mode == PresenceMode::Wait;
        if waits {
            self.end_wait();
            return;
        }
        self.drop_left();
    }

    fn sync_waiting(&mut self, items: Vec<(K, T)>) {
        let leaving = self.leaving_without(&items);
        let have_all_left = leaving.iter().all(|entry| entry.has_left);
        if have_all_left {
            self.entries = self.present_entries(items);
            self.waiting = None;
            return;
        }
        self.entries = leaving;
        self.waiting = Some(items);
    }

    fn end_wait(&mut self) {
        let is_still_leaving = self.entries.iter().any(is_leaving);
        if is_still_leaving {
            return;
        }
        let waiting = self.waiting.take();
        let Some(items) = waiting else {
            return;
        };
        self.entries = self.present_entries(items);
    }

    fn leaving_without(&self, items: &[(K, T)]) -> Vec<PresenceListEntry<K, T>> {
        let mut leaving = Vec::new();
        for entry in &self.entries {
            let is_kept = items.iter().any(|(key, _)| *key == entry.key);
            if is_kept {
                continue;
            }
            let gone_entry = gone(entry);
            leaving.push(gone_entry);
        }
        leaving
    }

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

    fn id_for(&mut self, key: &K) -> u64 {
        let entry = self.entry(key);
        if let Some(entry) = entry {
            return entry.id;
        }
        let id = self.next_id;
        self.next_id += 1;
        id
    }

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
