#![allow(dead_code, reason = "a project calls it where a log grows")]

use gpui::{ScrollHandle, canvas};
use ndekoui_gpui::motion::{ScrollContainer, use_scroll_container};
use ndekoui_gpui::prelude::*;

const PINNED_SLACK_PX: f64 = 24.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowBottomOptions {
    pub tracks_pinned: bool,
}

/// What the last draw saw: how far the box was scrolled, and how far it could be.
#[derive(Clone, Copy, Default, PartialEq)]
struct Seen {
    top: f64,
    room: f64,
}

/// The scroll box takes `.track_scroll(&follow.handle())`, its content `.child(follow.probe())`.
#[derive(Clone, Copy, PartialEq)]
pub struct FollowBottom {
    container: ScrollContainer,
    tracks_pinned: bool,
    pinned: CopyValue<bool>,
    pinned_state: Signal<bool>,
    seen: CopyValue<Seen>,
}

impl FollowBottom {
    pub fn is_pinned(&self) -> bool {
        self.pinned_state.get()
    }

    pub fn handle(&self) -> ScrollHandle {
        self.container.handle()
    }

    /// For `.scroller(..)` of an element of `ndekoui_gpui::html`.
    pub fn container(&self) -> ScrollContainer {
        self.container
    }

    pub fn probe(&self) -> impl IntoElement + use<> {
        let follow = *self;
        canvas(move |_, _, _| follow.update_pinned(), |_, (), _, _| {})
            .absolute()
            .inset_0()
    }

    fn pin(self, next_pinned: bool) {
        self.pinned.set(next_pinned);
        if !self.tracks_pinned {
            return;
        }
        let is_same = *self.pinned_state.peek() == next_pinned;
        if is_same {
            return;
        }
        self.pinned_state.set(next_pinned);
    }

    fn update_pinned(self) {
        let room = f64::from(self.handle().max_offset().y);
        let now = Seen {
            top: self.container.scroll_top(),
            room,
        };
        let last = *self.seen.peek();
        self.seen.set(now);
        let moved_up = now.top < last.top;
        let has_grown = now.room > last.room;
        if has_grown && !moved_up {
            self.follow();
            return;
        }
        let is_near_bottom = now.room - now.top <= PINNED_SLACK_PX;
        if is_near_bottom {
            self.pin(true);
            return;
        }
        if moved_up {
            self.pin(false);
        }
    }

    pub fn follow(&self) {
        let is_following = *self.pinned.peek();
        if !is_following {
            return;
        }
        let room = self.handle().max_offset().y;
        self.container.scroll_to_top(f64::from(room));
    }

    pub fn jump_to_bottom(&self) {
        self.pin(true);
        self.container.glide_to_bottom();
    }
}

#[track_caller]
pub fn use_follow_bottom(
    window: &mut Window,
    cx: &mut App,
    options: FollowBottomOptions,
) -> FollowBottom {
    let container = use_scroll_container(window, cx);
    let pinned = use_hook(window, cx, || CopyValue::new(true));
    let pinned_state = use_signal(window, cx, || true);
    let seen = use_hook(window, cx, || CopyValue::new(Seen::default()));
    FollowBottom {
        container,
        tracks_pinned: options.tracks_pinned,
        pinned,
        pinned_state,
        seen,
    }
}
