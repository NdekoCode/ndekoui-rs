use ndekoui_gpui::motion::{ElementInView, InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

#[derive(Clone, Copy, PartialEq)]
pub struct OnScreen {
    view: ElementInView,
    pub is_on_screen: bool,
}

impl OnScreen {
    pub fn probe(&self) -> impl IntoElement + use<> {
        self.view.probe()
    }
}

#[track_caller]
pub fn use_on_screen(window: &mut Window, cx: &mut App) -> OnScreen {
    let options = InViewOptions {
        amount: 0.0,
        ..InViewOptions::default()
    };
    let view = use_in_view_within(window, cx, options);
    let is_window_shown = use_document_visible(window, cx);
    let is_on_screen = view.is_in_view() && is_window_shown();
    OnScreen { view, is_on_screen }
}
