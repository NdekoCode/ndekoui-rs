use leptos::prelude::*;

use super::model::Notebook;

pub type Store = RwSignal<Notebook>;

pub fn act(store: Store, change: impl FnOnce(&mut Notebook)) {
    store.update(change);
}
