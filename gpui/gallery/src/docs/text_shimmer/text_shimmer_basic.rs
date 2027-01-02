use ndekoui_gpui::prelude::*;

use crate::components::core::text_shimmer::TextShimmer;

pub struct TextShimmerBasic {
    key: Key,
}

component!(TextShimmerBasic);
ndekoui_gpui::default_new!(TextShimmerBasic);

#[allow(dead_code)]
impl TextShimmerBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextShimmerBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextShimmer::new()
            .look(Look::new().text_size(px(13.0)))
            .text("Syncing your changes...")
            .duration(1.0)
    }
}
