use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct QuillmintMark {
    key: Key,
    look: Option<Look>,
}

component!(QuillmintMark);
ndekoui_gpui::default_new!(QuillmintMark);

#[allow(dead_code)]
impl QuillmintMark {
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

impl RenderOnce for QuillmintMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([Look::new().size_6().flex_shrink_0(), caller_looks]);
        paint::vector(24.0, 24.0)
            .look(look)
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 7.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::path("M17.5 5.5c-6 .5-9.5 4.5-10 11l2-1.5c3-.5 6.5-3.5 8-9.5Z")
                    .look(Look::new().fill(white())),
            )
            .shape(
                paint::path("M6.5 18.5h11")
                    .look(cn([
                        Look::new().stroke_width(px(1.5)),
                        Look::new().stroke(white().opacity(0.6)),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}
