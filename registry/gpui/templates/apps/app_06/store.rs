use ndekoui_gpui::prelude::*;

use super::model::Studio;

pub type Store = Signal<Studio>;

pub fn act(store: Store, change: impl FnOnce(&mut Studio)) {
    let mut studio = store.write();
    change(&mut studio);
}
