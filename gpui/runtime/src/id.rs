use std::cell::Cell;

use gpui::{App, Window};

use crate::state::use_hook;

const ID_PREFIX: &str = "ndekoui-";

thread_local! {
    static NEXT_NUMBER: Cell<u64> = const { Cell::new(0) };
}

#[track_caller]
pub fn use_id(window: &mut Window, cx: &mut App) -> String {
    use_hook(window, cx, || {
        let number = NEXT_NUMBER.get();
        NEXT_NUMBER.set(number + 1);
        format!("{ID_PREFIX}{number}")
    })
}
