use ndekoui_gpui::prelude::*;

use crate::components::core::text_shimmer_wave::TextShimmerWave;

pub struct TextShimmerWaveColor {
    key: Key,
}

component!(TextShimmerWaveColor);
ndekoui_gpui::default_new!(TextShimmerWaveColor);

#[allow(dead_code)]
impl TextShimmerWaveColor {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextShimmerWaveColor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextShimmerWave::new()
            .look(
                Look::new()
                    .var("base-color", theme().info_foreground)
                    .var("base-gradient-color", theme().info)
                    .dark(|look| {
                        look.var("base-color", theme().info_foreground)
                            .var("base-gradient-color", theme().info)
                    }),
            )
            .text("Creating the perfect dish...")
            .duration(1.0)
            .spread(1.0)
            .z_distance(1.0)
            .scale_distance(1.1)
            .rotate_y_distance(20.0)
    }
}
