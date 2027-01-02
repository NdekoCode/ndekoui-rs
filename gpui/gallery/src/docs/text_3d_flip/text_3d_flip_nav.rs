use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_3d_flip::Text3DFlip;
use crate::components::ui::button::{Button, ButtonVariant};

const LINKS: [&str; 4] = ["Overview", "Templates", "Change log", "Pricing"];

pub struct Text3DFlipNav {
    key: Key,
}

component!(Text3DFlipNav);
ndekoui_gpui::default_new!(Text3DFlipNav);

#[allow(dead_code)]
impl Text3DFlipNav {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Text3DFlipNav {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_1())
            .role(Role::Navigation)
            .aria_label("Product")
            .children(LINKS.into_iter().map(|label| {
                Button::new()
                    .key(label)
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .href("#")
                    .child(
                        Text3DFlip::new()
                            .text(label)
                            .back_look(Look::new().text_color(theme().primary_ink)),
                    )
            }))
    }
}
