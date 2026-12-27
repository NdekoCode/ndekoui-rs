use leptos::prelude::*;

use super::model::Recorder;

pub type Store = RwSignal<Recorder>;

pub fn act(store: Store, change: impl FnOnce(&mut Recorder)) {
    store.update(change);
}
