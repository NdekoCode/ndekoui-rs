use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct TallypotMark {
    key: Key,
}

component!(TallypotMark);
ndekoui_gpui::default_new!(TallypotMark);

#[allow(dead_code)]
impl TallypotMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TallypotMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(24.0, 24.0)
            .look(Look::new().size_6().flex_shrink_0())
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 12.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::rect(5.0, 7.5, 14.0, 9.0, 2.2)
                    .look(cn([
                        Look::new().stroke_width(px(1.6)),
                        Look::new().stroke(theme().primary_foreground),
                    ]))
                    .attribute("fill", "none"),
            )
            .shape(
                paint::rect(5.0, 10.5, 14.0, 2.0, 0.0)
                    .look(Look::new().fill(theme().primary_foreground.opacity(0.7))),
            )
            .shape(paint::circle(9.0, 14.6, 0.9).look(Look::new().fill(theme().primary_foreground)))
    }
}
