use ndekoui_gpui::icons::{ChevronDownIcon, PinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

pub struct Button38 {
    key: Key,
}

component!(Button38);
ndekoui_gpui::default_new!(Button38);

#[allow(dead_code)]
impl Button38 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button38 {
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
                    .size(ButtonSize::Icon)
                    .aria_label("Options")
                    .child(ChevronDownIcon::new()),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .child(PinIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("Pinned"),
            )
    }
}
