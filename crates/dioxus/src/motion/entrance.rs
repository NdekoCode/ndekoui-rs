use dioxus::prelude::*;

use crate::time::Frames;

pub fn use_entrance() -> Signal<bool> {
    let has_entered = use_signal(|| false);
    use_effect(move || {
        spawn(enter(has_entered));
    });
    has_entered
}

async fn enter(mut has_entered: Signal<bool>) {
    let mut frames = Frames::start();
    let _ = frames.next().await;
    let _ = frames.next().await;
    has_entered.set(true);
}
