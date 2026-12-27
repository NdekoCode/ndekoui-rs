use dioxus::prelude::*;

use super::model::Agenda;

pub type Store = Signal<Agenda>;

pub fn act(mut store: Store, change: impl FnOnce(&mut Agenda)) {
    let mut agenda = store.write();
    change(&mut agenda);
}
