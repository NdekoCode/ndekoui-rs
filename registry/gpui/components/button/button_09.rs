use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

pub struct Button09 {
    key: Key,
}

component!(Button09);
ndekoui_gpui::default_new!(Button09);

#[allow(dead_code)]
impl Button09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new().child("Continue").child(
            ArrowRightIcon::new().look(
                Look::new()
                    .mr_neg_1()
                    .opacity(0.6)
                    .transition(Moves::MOVE, 150, Curve::Default)
                    .group_hover("button", |look| look.translate_x(rems(0.125))),
            ),
        )
    }
}
