use leptos::prelude::*;

use super::model::Player;

pub type Store = RwSignal<Player>;

pub fn act(store: Store, change: impl FnOnce(&mut Player)) {
    store.update(change);
}
