//! The moment an element may leave its first look, for elements that enter
//! when they mount, as motion plays `initial` to `animate`. The page must
//! have drawn the first look, or the browser runs no transition from it.

use leptos::prelude::*;

/// `false` on the server and until the page has drawn the component once,
/// then `true`. Draw the first look while it is `false`, and the next one
/// with its transition after.
pub fn use_entrance() -> Signal<bool> {
    let has_entered = RwSignal::new(false);
    // Effects run after mount, and never on the server. The first frame
    // draws the first look, and the second one starts the move.
    Effect::new(move |_| {
        let enter = move || {
            has_entered.try_set(true);
        };
        request_animation_frame(move || request_animation_frame(enter));
    });
    has_entered.into()
}
