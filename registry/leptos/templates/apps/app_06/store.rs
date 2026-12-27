use leptos::prelude::*;

use super::model::Studio;

pub type Store = RwSignal<Studio>;

pub fn act(store: Store, change: impl FnOnce(&mut Studio)) {
    store.update(change);
}
