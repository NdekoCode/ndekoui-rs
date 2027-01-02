use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct TallyfoldMark {
    key: Key,
    look: Option<Look>,
}

component!(TallyfoldMark);
ndekoui_gpui::default_new!(TallyfoldMark);

#[allow(dead_code)]
impl TallyfoldMark {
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

impl RenderOnce for TallyfoldMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([Look::new().size_6().flex_shrink_0(), caller_looks]);
        paint::vector(24.0, 24.0)
            .look(look)
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 7.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::path("M7.5 5.5h6l3 3v9a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1v-11a1 1 0 0 1 1-1Z")
                    .look(Look::new().fill(white())),
            )
            .shape(paint::path("M13.5 5.5v3h3Z").look(Look::new().fill(white().opacity(0.6))))
            .shape(
                paint::path("M9 12h6M9 15h4")
                    .look(cn([
                        Look::new().stroke_width(px(1.5)),
                        Look::new().stroke(theme().primary),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}
