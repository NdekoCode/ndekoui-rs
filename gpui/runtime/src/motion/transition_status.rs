use gpui::{App, Window};
use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};

use crate::callback::Callback;
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

struct Status {
    state: TransitionState,
    is_open: bool,
    has_been_drawn: bool,
    changed_at: Option<f64>,
}

/// The steps of something that opens and closes: starting for one draw, open, then ending for
/// the length of its exit.
#[derive(Clone, Copy, PartialEq)]
pub struct TransitionPresence {
    status: CopyValue<Status>,
}

impl TransitionPresence {
    pub fn is_mounted(&self) -> bool {
        self.status.with(|status| status.state.is_mounted())
    }

    pub fn status(&self) -> Option<TransitionStatus> {
        self.status.with(|status| status.state.status())
    }

    pub fn starting_style(&self) -> bool {
        self.status() == Some(TransitionStatus::Starting)
    }

    pub fn ending_style(&self) -> bool {
        self.status() == Some(TransitionStatus::Ending)
    }

    pub fn set_mounted(&self, mounted: bool) {
        self.status.with_mut(|status| {
            status.state = status.state.mounted_set(status.is_open, mounted);
        });
    }
}

/// `milliseconds` is the length of the move: nothing else tells when a look has moved.
#[track_caller]
pub fn use_transition_status(
    window: &mut Window,
    cx: &mut App,
    is_open: bool,
    milliseconds: f64,
) -> TransitionPresence {
    let options = TransitionOptions::default();
    use_transition_status_with(window, cx, is_open, milliseconds, options, None)
}

/// `on_complete` runs at the end of each opening and each closing.
#[track_caller]
pub fn use_transition_status_then(
    window: &mut Window,
    cx: &mut App,
    is_open: bool,
    milliseconds: f64,
    on_complete: Callback<bool>,
) -> TransitionPresence {
    let options = TransitionOptions::default();
    let on_complete = Some(on_complete);
    use_transition_status_with(window, cx, is_open, milliseconds, options, on_complete)
}

#[track_caller]
pub fn use_transition_status_with(
    window: &mut Window,
    cx: &mut App,
    is_open: bool,
    milliseconds: f64,
    options: TransitionOptions,
    on_complete: Option<Callback<bool>>,
) -> TransitionPresence {
    let status = use_hook(window, cx, || {
        CopyValue::new(Status {
            state: TransitionState::with_options(is_open, options),
            is_open,
            has_been_drawn: false,
            changed_at: options.animate_initial_open.then(now_ms),
        })
    });
    let now = now_ms();
    let mut kept = status.write();
    let has_toggled = kept.is_open != is_open;
    if has_toggled {
        kept.is_open = is_open;
        kept.changed_at = Some(now);
        kept.has_been_drawn = false;
    }
    kept.state = kept.state.toggled(is_open);
    if kept.has_been_drawn {
        kept.state = kept.state.frame_drawn(is_open);
    }
    kept.has_been_drawn = true;
    let is_complete = kept
        .changed_at
        .is_some_and(|changed_at| now - changed_at >= milliseconds);
    if is_complete {
        kept.changed_at = None;
        kept.state = kept.state.animations_finished(is_open);
    }
    let is_moving = kept.changed_at.is_some() || kept.state.waits_for_frame(is_open);
    drop(kept);
    if is_moving {
        window.request_animation_frame();
    }
    if let Some(on_complete) = on_complete.filter(|_| is_complete) {
        on_complete.call(is_open);
    }
    TransitionPresence { status }
}
