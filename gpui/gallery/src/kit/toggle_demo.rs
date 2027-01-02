use ndekoui_gpui::icons::{EyeIcon, PinIcon, StarIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::{Toggle, ToggleVariant};

pub struct ToggleDemo {
    key: Key,
}

component!(ToggleDemo);
ndekoui_gpui::default_new!(ToggleDemo);

#[allow(dead_code)]
impl ToggleDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToggleDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_2(),
            )
            .child(
                Toggle::new()
                    .aria_label("Pin to sidebar")
                    .default_pressed(true)
                    .child(PinIcon::new()),
            )
            .child(
                Toggle::new()
                    .variant(ToggleVariant::Outline)
                    .aria_label("Add to favourites")
                    .child(StarIcon::new()),
            )
            .child(
                Toggle::new()
                    .variant(ToggleVariant::Outline)
                    .child(EyeIcon::new())
                    .child("Show archived"),
            )
    }
}
