use ndekoui_gpui::icons::SquareArrowOutUpRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

pub struct Button37 {
    key: Key,
}

component!(Button37);
ndekoui_gpui::default_new!(Button37);

#[allow(dead_code)]
impl Button37 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button37 {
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
                    .child("Preview"),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Open link")
                    .child(SquareArrowOutUpRightIcon::new()),
            )
    }
}
