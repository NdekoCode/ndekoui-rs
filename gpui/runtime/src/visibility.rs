use std::cell::OnceCell;
use std::rc::Rc;

use gpui::{App, Subscription, Window};

use crate::state::{ReadSignal, use_hook, use_signal};

/// Whether the window can be seen: false when it is minimized or fully covered.
#[track_caller]
pub fn use_document_visible(window: &mut Window, cx: &mut App) -> ReadSignal<bool> {
    let is_visible_now = window.is_visible();
    let is_visible = use_signal(window, cx, || is_visible_now);
    let following = use_hook(window, cx, || Rc::new(OnceCell::<Subscription>::new()));
    following.get_or_init(|| {
        window.observe_window_visibility(move |visibility, _, _| {
            is_visible.set(visibility.is_visible());
        })
    });
    is_visible
}
