use ndekoui_gpui::prelude::*;

use super::model::Cabinet;

pub type Store = Signal<Cabinet>;

pub fn act(store: Store, change: impl FnOnce(&mut Cabinet)) {
    let mut cabinet = store.write();
    change(&mut cabinet);
}
