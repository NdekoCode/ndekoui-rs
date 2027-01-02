use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;

pub struct Badge06 {
    key: Key,
}

component!(Badge06);
ndekoui_gpui::default_new!(Badge06);

#[allow(dead_code)]
impl Badge06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Badge::new()
            .look(
                Look::new()
                    .items_baseline()
                    .gap_1p5()
                    .line_height(rems(1.25)),
            )
            .child("Issues")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(10.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()
                            .opacity(0.6),
                    )
                    .child("73"),
            )
    }
}
