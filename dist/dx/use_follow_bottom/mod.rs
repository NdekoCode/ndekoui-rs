#![allow(dead_code, reason = "a project calls it where a log grows")]

use std::rc::Rc;

use dioxus::html::ScrollBehavior;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;

const PINNED_SLACK_PX: f64 = 24.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowBottomOptions {
    pub tracks_pinned: bool,
}

#[derive(Clone, Copy)]
pub struct FollowBottom {
    scroller: Signal<Option<Rc<MountedData>>>,
    tracks_pinned: bool,
    pinned: Signal<bool>,
    pinned_state: Signal<bool>,
    last_top: Signal<f64>,
}

impl FollowBottom {
    pub fn is_pinned(&self) -> bool {
        let pinned_state = self.pinned_state;
        pinned_state()
    }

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

    pub fn follow(&self) {
        let is_following = *self.pinned.peek();
        if !is_following {
            return;
        }
        scroll_to_bottom(self.scroller, ScrollBehavior::Instant);
    }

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
