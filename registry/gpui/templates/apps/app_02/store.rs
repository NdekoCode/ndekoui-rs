use ndekoui_gpui::prelude::*;

use super::model::Notebook;

pub type Store = Signal<Notebook>;

pub fn act(store: Store, change: impl FnOnce(&mut Notebook)) {
    let mut notebook = store.write();
    change(&mut notebook);
}
