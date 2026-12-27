use dioxus::prelude::*;

use super::model::Cabinet;

pub type Store = Signal<Cabinet>;

pub fn act(mut store: Store, change: impl FnOnce(&mut Cabinet)) {
    let mut cabinet = store.write();
    change(&mut cabinet);
}
