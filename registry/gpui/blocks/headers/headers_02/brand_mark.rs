use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct FernpostMark {
    key: Key,
}

component!(FernpostMark);
ndekoui_gpui::default_new!(FernpostMark);

#[allow(dead_code)]
impl FernpostMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FernpostMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(24.0, 24.0)
            .look(Look::new().size_6().flex_shrink_0())
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 12.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::path(
                    "M7 8.5h10a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1Z",
                )
                .look(Look::new().fill(white().opacity(0.25))),
            )
            .shape(
                paint::path("m6.5 9 5.5 3.75L17.5 9")
                    .look(cn([
                        Look::new().stroke_width(px(1.6)),
                        Look::new().stroke(white()),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
    }
}
