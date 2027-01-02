use ndekoui_gpui::prelude::*;

use crate::components::core::text_3d_flip::{
    Text3DFlip, Text3DFlipDirection, Text3DFlipStaggerFrom,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct Text3DFlipButton {
    key: Key,
}

component!(Text3DFlipButton);
ndekoui_gpui::default_new!(Text3DFlipButton);

#[allow(dead_code)]
impl Text3DFlipButton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Text3DFlipButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_3())
            .child(
                Button::new().size(ButtonSize::Lg).child(
                    Text3DFlip::new()
                        .text("Book a walkthrough")
                        .stagger_from(Text3DFlipStaggerFrom::Center)
                        .stagger(0.025),
                ),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Lg)
                    .variant(ButtonVariant::Outline)
                    .child(
                        Text3DFlip::new()
                            .text("Read the guide")
                            .direction(Text3DFlipDirection::Right)
                            .stagger(0.02),
                    ),
            )
    }
}
