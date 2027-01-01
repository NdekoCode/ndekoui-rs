use ndekoui_gpui::icons::{EllipsisIcon, FilesIcon, FilmIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

pub struct Button33 {
    key: Key,
}

component!(Button33);
ndekoui_gpui::default_new!(Button33);

#[allow(dead_code)]
impl Button33 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button33 {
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
                    .child(FilesIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("Files"),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .variant(ButtonVariant::Outline)
                    .child(FilmIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("Media"),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("More options")
                    .child(EllipsisIcon::new()),
            )
    }
}
