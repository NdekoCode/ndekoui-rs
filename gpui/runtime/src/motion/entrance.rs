use gpui::{App, Window};

use crate::state::{CopyValue, Signal, use_hook};

const UNSEEN_DRAWS: u8 = 1;

/// `false` on the first draw and `true` from the next one: a look that moves can start from there.
#[track_caller]
pub fn use_entrance(window: &mut Window, cx: &mut App) -> Signal<bool> {
    let (has_entered, draws) = use_hook(window, cx, || {
        let draws: CopyValue<u8> = CopyValue::new(0);
        (Signal::new(false), draws)
    });
    if has_entered.get() {
        return has_entered;
    }
    let drawn = *draws.peek();
    if drawn < UNSEEN_DRAWS {
        draws.set(drawn + 1);
        window.request_animation_frame();
        return has_entered;
    }
    has_entered.set(true);
    has_entered
}
