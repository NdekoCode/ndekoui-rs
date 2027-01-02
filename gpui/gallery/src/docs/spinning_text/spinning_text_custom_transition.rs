use ndekoui_gpui::motion::{CubicBezier, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::spinning_text::SpinningText;

const TURN: Transition = Transition::tween(6.0, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

pub struct SpinningTextCustomTransition {
    key: Key,
}

component!(SpinningTextCustomTransition);
ndekoui_gpui::default_new!(SpinningTextCustomTransition);

#[allow(dead_code)]
impl SpinningTextCustomTransition {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpinningTextCustomTransition {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        SpinningText::new()
            .look(Look::new().text_color(theme().foreground).font_family(MONO))
            .text(" •  • ")
            .radius(7.0)
            .font_size(1.0)
            .transition(TURN)
    }
}
