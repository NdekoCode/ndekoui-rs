use ndekoui_gpui::icons::{FlipHorizontalIcon, FlipVerticalIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l_full())
        .last(|look| look.rounded_r_full())
        .focus_visible(|look| look.z(10))
}

pub struct Button31 {
    key: Key,
}

component!(Button31);
ndekoui_gpui::default_new!(Button31);

#[allow(dead_code)]
impl Button31 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button31 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_px())),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Flip horizontal")
                    .child(FlipHorizontalIcon::new()),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Flip vertical")
                    .child(FlipVerticalIcon::new()),
            )
    }
}
