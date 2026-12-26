#![allow(dead_code, reason = "a project calls it where a log grows")]

use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::motion::{MeasuredElement, use_measured_size};

const PINNED_SLACK_PX: i32 = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowBottomOptions {
    pub tracks_pinned: bool,
}

#[derive(Clone, Copy)]
pub struct FollowBottom {
    pub scroller: NodeRef<Div>,
    pub content: MeasuredElement,
    tracks_pinned: bool,
    pinned: StoredValue<bool>,
    pinned_state: RwSignal<bool>,
    last_top: StoredValue<i32>,
}

impl FollowBottom {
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

pub fn use_follow_bottom(options: FollowBottomOptions) -> FollowBottom {
    let scroller = NodeRef::<Div>::new();
    let content = use_measured_size();
    let pinned = StoredValue::new(true);
    let pinned_state = RwSignal::new(true);
    let last_top = StoredValue::new(0);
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
