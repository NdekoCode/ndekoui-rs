use ndekoui_gpui::prelude::*;

use super::model::Agenda;

pub type Store = Signal<Agenda>;

pub fn act(store: Store, change: impl FnOnce(&mut Agenda)) {
    let mut agenda = store.write();
    change(&mut agenda);
}
