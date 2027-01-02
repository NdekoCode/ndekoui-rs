use ndekoui_gpui::motion::{ElementInView, InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

#[derive(Clone, Copy, PartialEq)]
pub struct PlayWhileSeen {
    view: ElementInView,
    pub is_on_screen: bool,
    pub is_playing: bool,
    pub is_still: bool,
}

impl PlayWhileSeen {
    pub fn probe(&self) -> impl IntoElement + use<> {
        self.view.probe()
    }
}

#[track_caller]
pub fn use_play_while_seen(window: &mut Window, cx: &mut App) -> PlayWhileSeen {
    let options = InViewOptions {
        amount: 0.2,
        ..InViewOptions::default()
    };
    let view = use_in_view_within(window, cx, options);
    let is_tab_visible = use_document_visible(window, cx);
    let is_still = use_prefers_reduced_motion(window, cx)();
    let is_on_screen = view.is_in_view() && is_tab_visible();
    let is_playing = is_on_screen && !is_still;
    PlayWhileSeen {
        view,
        is_on_screen,
        is_playing,
        is_still,
    }
}
