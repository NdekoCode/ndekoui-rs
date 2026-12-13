//! A scroller that follows its last line only while a person has not
//! scrolled away from it, as ndekoui's `useFollowBottom`. `scroller` goes on
//! the element that scrolls, with `update_pinned` on its scroll, and
//! `content` on the element inside it that grows.
//!
//! ```ignore
//! use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
//!
//! let follow = use_follow_bottom(FollowBottomOptions::default());
//! view! {
//!     <div node_ref=follow.scroller on:scroll=move |_| follow.update_pinned() class="overflow-y-auto">
//!         <div node_ref=follow.content.node()>{children()}</div>
//!     </div>
//! }
//! ```

#![allow(dead_code, reason = "a project calls it where a log grows")]

use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::motion::{MeasuredElement, use_measured_size};

/// How far from the last line a scroller still counts as following it.
const PINNED_SLACK_PX: i32 = 24;

/// What `use_follow_bottom` takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowBottomOptions {
    /// Keeps `is_pinned` up to date, for a scroller that offers a way back
    /// to its last line. Without it `is_pinned` stays true.
    pub tracks_pinned: bool,
}

/// A scroller that follows its last line, as `use_follow_bottom` gives it.
#[derive(Clone, Copy)]
pub struct FollowBottom {
    /// The `node_ref` of the element that scrolls.
    pub scroller: NodeRef<Div>,
    /// The element inside the scroller that grows: `content.node()` is its
    /// `node_ref`.
    pub content: MeasuredElement,
    tracks_pinned: bool,
    /// Whether the scroller follows its last line, read when the content
    /// grows.
    pinned: StoredValue<bool>,
    /// The same, for the view, kept only when the options track it.
    pinned_state: RwSignal<bool>,
    last_top: StoredValue<i32>,
}

impl FollowBottom {
    /// Whether the scroller follows its last line, followed as it changes.
    pub fn is_pinned(&self) -> bool {
        self.pinned_state.get()
    }

    fn pin(&self, next_pinned: bool) {
        self.pinned.set_value(next_pinned);
        if !self.tracks_pinned {
            return;
        }
        let is_pinned = self.pinned_state.get_untracked();
        if is_pinned == next_pinned {
            return;
        }
        self.pinned_state.set(next_pinned);
    }

    /// For the scroller's `on:scroll`. Only a move upward unpins. Content
    /// that grows between our own scroll to the bottom and the event it
    /// raises would otherwise read as a person leaving the last line.
    pub fn update_pinned(&self) {
        let Some(scroller) = self.scroller.get_untracked() else {
            return;
        };
        let top = scroller.scroll_top();
        let bottom = top + scroller.client_height();
        let distance = scroller.scroll_height() - bottom;
        let is_near_bottom = distance <= PINNED_SLACK_PX;
        let moved_up = top < self.last_top.get_value();
        self.last_top.set_value(top);
        if is_near_bottom {
            self.pin(true);
            return;
        }
        if moved_up {
            self.pin(false);
        }
    }

    /// Scrolls smoothly back to the last line, which the scroller follows
    /// again.
    pub fn jump_to_bottom(&self) {
        let Some(scroller) = self.scroller.get_untracked() else {
            return;
        };
        self.pin(true);
        let options = ScrollToOptions::new();
        let bottom = f64::from(scroller.scroll_height());
        options.set_top(bottom);
        options.set_behavior(ScrollBehavior::Smooth);
        scroller.scroll_to_with_scroll_to_options(&options);
    }
}

/// A scroller that keeps to its last line as its content grows, until a
/// person scrolls up, and again once they come back near it.
pub fn use_follow_bottom(options: FollowBottomOptions) -> FollowBottom {
    let scroller = NodeRef::<Div>::new();
    let content = use_measured_size();
    let pinned = StoredValue::new(true);
    let pinned_state = RwSignal::new(true);
    let last_top = StoredValue::new(0);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let size = content.size();
        if size.is_none() {
            return;
        }
        let is_following = pinned.get_value();
        if !is_following {
            return;
        }
        let Some(element) = scroller.get_untracked() else {
            return;
        };
        let bottom = element.scroll_height();
        element.set_scroll_top(bottom);
    });
    FollowBottom {
        scroller,
        content,
        tracks_pinned: options.tracks_pinned,
        pinned,
        pinned_state,
        last_top,
    }
}
