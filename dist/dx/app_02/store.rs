use dioxus::prelude::*;

use super::model::Notebook;

pub type Store = Signal<Notebook>;

pub fn act(mut store: Store, change: impl FnOnce(&mut Notebook)) {
    let mut notebook = store.write();
    change(&mut notebook);
}
