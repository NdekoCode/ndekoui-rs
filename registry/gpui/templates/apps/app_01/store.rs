use ndekoui_gpui::prelude::*;

use super::model::Player;

pub type Store = Signal<Player>;

pub fn act(store: Store, change: impl FnOnce(&mut Player)) {
    let mut player = store.write();
    change(&mut player);
}
