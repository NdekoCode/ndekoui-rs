//! The moment an element may leave its first look, for elements that enter
//! when they mount, as motion plays `initial` to `animate`. The page must
//! have drawn the first look, or the browser runs no transition from it.

use dioxus::prelude::*;

use crate::time::Frames;

/// `false` on the server and until the page has drawn the component once,
/// then `true`. Draw the first look while it is `false`, and the next one
/// with its transition after.
pub fn use_entrance() -> Signal<bool> {
    let has_entered = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        spawn(enter(has_entered));
    });
    has_entered
}

/// The first frame draws the first look, and the second one starts the
/// move.
async fn enter(mut has_entered: Signal<bool>) {
    let mut frames = Frames::start();
    let _ = frames.next().await;
    let _ = frames.next().await;
    has_entered.set(true);
}
