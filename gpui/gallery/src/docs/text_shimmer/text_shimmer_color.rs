use ndekoui_gpui::prelude::*;

use crate::components::core::text_shimmer::TextShimmer;

pub struct TextShimmerColor {
    key: Key,
}

component!(TextShimmerColor);
ndekoui_gpui::default_new!(TextShimmerColor);

#[allow(dead_code)]
impl TextShimmerColor {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextShimmerColor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextShimmer::new()
            .look(
                Look::new()
                    .text_xl()
                    .line_height(rems(1.75))
                    .font_weight(FontWeight::MEDIUM)
                    .var("base-color", theme().info_foreground)
                    .var("base-gradient-color", mix(theme().info, white(), 0.3))
                    .dark(|look| {
                        look.var("base-color", theme().info_foreground).var(
                            "base-gradient-color",
                            mix(theme().info_foreground, white(), 0.4),
                        )
                    }),
            )
            .text("Hi, how are you?")
            .duration(1.2)
    }
}
