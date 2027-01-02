use ndekoui_gpui::prelude::*;

use crate::components::core::text_shimmer_wave::TextShimmerWave;

pub struct TextShimmerWaveBasic {
    key: Key,
}

component!(TextShimmerWaveBasic);
ndekoui_gpui::default_new!(TextShimmerWaveBasic);

#[allow(dead_code)]
impl TextShimmerWaveBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextShimmerWaveBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextShimmerWave::new()
            .look(Look::new().text_size(px(13.0)))
            .text("Syncing your changes...")
            .duration(1.0)
    }
}
