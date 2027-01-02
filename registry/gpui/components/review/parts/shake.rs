use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::{CopyValue, use_hook};

/// Shakes the element that carries `mover()` once, when it appears.
#[derive(Clone, Copy, PartialEq)]
pub struct Shake {
    name: CopyValue<String>,
}

impl Shake {
    pub fn mover(&self) -> page::Shaken {
        page::shaken(self.name.peek().clone())
    }
}

#[track_caller]
pub fn use_shake(window: &mut Window, cx: &mut App) -> Shake {
    let id = use_id(window, cx);
    let is_still = use_prefers_reduced_motion(window, cx)();
    let name = use_hook(window, cx, || {
        if !is_still {
            page::shake(&id);
        }
        CopyValue::new(id)
    });
    Shake { name }
}
