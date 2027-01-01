use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::ToggleVariant;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

fn item_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

pub struct Button34 {
    key: Key,
}

component!(Button34);
ndekoui_gpui::default_new!(Button34);

#[allow(dead_code)]
impl Button34 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button34 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ToggleGroup::new()
            .look(
                Look::new()
                    .gap_0()
                    .children_look(|look| look.not_first(|look| look.ml_neg_px())),
            )
            .variant(ToggleVariant::Outline)
            .aria_label("Text alignment")
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("left")
                    .child("Left"),
            )
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("center")
                    .child("Center"),
            )
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("right")
                    .child("Right"),
            )
    }
}
