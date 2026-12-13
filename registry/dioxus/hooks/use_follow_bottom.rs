//! A scroller that follows its last line only while a person has not
//! scrolled away from it, as ndekoui's `useFollowBottom`. `on_mounted` and
//! `update_pinned` go on the element that scrolls, `follow` on the resize
//! of the element inside it that grows.
//!
//! ```ignore
//! use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
//!
//! let follow = use_follow_bottom(FollowBottomOptions::default());
//! rsx! {
//!     div {
//!         class: "overflow-y-auto",
//!         onmounted: move |event| follow.on_mounted(event),
//!         onscroll: move |event| follow.update_pinned(event),
//!         div { onresize: move |_| follow.follow(), {children} }
//!     }
//! }
//! ```

#![allow(dead_code, reason = "a project calls it where a log grows")]

use std::rc::Rc;

use dioxus::html::ScrollBehavior;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;

/// How far from the last line a scroller still counts as following it.
const PINNED_SLACK_PX: f64 = 24.0;

/// What `use_follow_bottom` takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowBottomOptions {
    /// Keeps `is_pinned` up to date, for a scroller that offers a way back
    /// to its last line. Without it scrolling never draws the component
    /// again and `is_pinned` stays true.
    pub tracks_pinned: bool,
}

/// A scroller that follows its last line, as `use_follow_bottom` gives it.
#[derive(Clone, Copy)]
pub struct FollowBottom {
    scroller: Signal<Option<Rc<MountedData>>>,
    tracks_pinned: bool,
    /// Whether the scroller follows its last line, read when the content
    /// grows.
    pinned: Signal<bool>,
    /// The same, for the view, kept only when the options track it.
    pinned_state: Signal<bool>,
    last_top: Signal<f64>,
}

impl FollowBottom {
    /// Whether the scroller follows its last line. Reading it draws the
    /// component again when it changes.
    pub fn is_pinned(&self) -> bool {
        let pinned_state = self.pinned_state;
        pinned_state()
    }

    /// For the scroller's `onmounted`.
    pub fn on_mounted(&self, event: MountedEvent) {
        let mut scroller = self.scroller;
        scroller.set(Some(event.data()));
    }

    fn pin(&self, next_pinned: bool) {
        let mut pinned = self.pinned;
        pinned.set(next_pinned);
        if !self.tracks_pinned {
            return;
        }
        let mut pinned_state = self.pinned_state;
        let current = *pinned_state.peek();
        if current == next_pinned {
            return;
        }
        pinned_state.set(next_pinned);
    }

    /// For the scroller's `onscroll`. Only a move upward unpins. Content
    /// that grows between our own scroll to the bottom and the event it
    /// raises would otherwise read as a person leaving the last line.
    pub fn update_pinned(&self, event: ScrollEvent) {
        let top = event.scroll_top();
        let client_height = f64::from(event.client_height());
        let bottom = top + client_height;
        let scroll_height = f64::from(event.scroll_height());
        let distance = scroll_height - bottom;
        let is_near_bottom = distance <= PINNED_SLACK_PX;
        let mut last_top = self.last_top;
        let moved_up = top < *last_top.peek();
        last_top.set(top);
        if is_near_bottom {
            self.pin(true);
            return;
        }
        if moved_up {
            self.pin(false);
        }
    }

    /// For the content's `onresize`: a scroller that follows goes to its
    /// new bottom.
    pub fn follow(&self) {
        let is_following = *self.pinned.peek();
        if !is_following {
            return;
        }
        scroll_to_bottom(self.scroller, ScrollBehavior::Instant);
    }

    /// Scrolls smoothly back to the last line, which the scroller follows
    /// again.
    pub fn jump_to_bottom(&self) {
        self.pin(true);
        scroll_to_bottom(self.scroller, ScrollBehavior::Smooth);
    }
}

fn scroll_to_bottom(scroller: Signal<Option<Rc<MountedData>>>, behavior: ScrollBehavior) {
    let Some(element) = scroller.peek().clone() else {
        return;
    };
    spawn(async move {
        let Ok(size) = element.get_scroll_size().await else {
            return;
        };
        let bottom = PixelsVector2D::new(0.0, size.height);
        let _ = element.scroll(bottom, behavior).await;
    });
}

/// A scroller that keeps to its last line as its content grows, until a
/// person scrolls up, and again once they come back near it.
pub fn use_follow_bottom(options: FollowBottomOptions) -> FollowBottom {
    let scroller = use_signal(|| None);
    let pinned = use_signal(|| true);
    let pinned_state = use_signal(|| true);
    let last_top = use_signal(|| 0.0);
    FollowBottom {
        scroller,
        tracks_pinned: options.tracks_pinned,
        pinned,
        pinned_state,
        last_top,
    }
}
