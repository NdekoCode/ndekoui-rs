use dioxus::prelude::*;

use super::model::Recorder;

pub type Store = Signal<Recorder>;

pub fn act(mut store: Store, change: impl FnOnce(&mut Recorder)) {
    let mut recorder = store.write();
    change(&mut recorder);
}
