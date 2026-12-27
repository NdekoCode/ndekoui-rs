use dioxus::prelude::*;

use super::model::Chat;

pub type Store = Signal<Chat>;

pub fn act(mut store: Store, change: impl FnOnce(&mut Chat)) {
    let mut chat = store.write();
    change(&mut chat);
}
