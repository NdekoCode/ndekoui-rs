use leptos::prelude::*;

use super::model::Cabinet;

pub type Store = RwSignal<Cabinet>;

pub fn act(store: Store, change: impl FnOnce(&mut Cabinet)) {
    store.update(change);
}
