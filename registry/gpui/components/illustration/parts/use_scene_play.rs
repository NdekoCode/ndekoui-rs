use ndekoui_gpui::motion::{ElementInView, InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

const IN_VIEW_SHARE: f64 = 0.3;

#[derive(Clone, Copy, PartialEq)]
pub struct ScenePlay {
    view: ElementInView,
    pub is_playing: bool,
    pub is_still: bool,
}

impl ScenePlay {
    pub fn probe(&self) -> impl IntoElement + use<> {
        self.view.probe()
    }
}

#[track_caller]
pub fn use_scene_play(window: &mut Window, cx: &mut App) -> ScenePlay {
    let options = InViewOptions {
        amount: IN_VIEW_SHARE,
        ..InViewOptions::default()
    };
    let view = use_in_view_within(window, cx, options);
    let is_tab_visible = use_document_visible(window, cx);
    let is_still = use_prefers_reduced_motion(window, cx)();
    let is_on_screen = view.is_in_view() && is_tab_visible();
    let is_playing = is_on_screen && !is_still;
    ScenePlay {
        view,
        is_playing,
        is_still,
    }
}
