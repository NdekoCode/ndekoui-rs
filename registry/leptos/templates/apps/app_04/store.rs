use leptos::prelude::*;

use super::model::Chat;

pub type Store = RwSignal<Chat>;

pub fn act(store: Store, change: impl FnOnce(&mut Chat)) {
    store.update(change);
}
