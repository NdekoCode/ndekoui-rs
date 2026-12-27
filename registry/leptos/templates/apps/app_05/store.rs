use leptos::prelude::*;

use super::model::Agenda;

pub type Store = RwSignal<Agenda>;

pub fn act(store: Store, change: impl FnOnce(&mut Agenda)) {
    store.update(change);
}
