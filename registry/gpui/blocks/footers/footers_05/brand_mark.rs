use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct TidepostMark {
    key: Key,
    look: Option<Look>,
}

component!(TidepostMark);
ndekoui_gpui::default_new!(TidepostMark);

#[allow(dead_code)]
impl TidepostMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TidepostMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([Look::new().size_6().flex_shrink_0(), caller_looks]);
        paint::vector(24.0, 24.0)
            .look(look)
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 7.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::path("M5.5 10.5c2.2-1.8 4.3-1.8 6.5 0s4.3 1.8 6.5 0")
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().stroke(white()),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
            .shape(
                paint::path("M5.5 14.5c2.2-1.8 4.3-1.8 6.5 0s4.3 1.8 6.5 0")
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().stroke(white().opacity(0.6)),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}
