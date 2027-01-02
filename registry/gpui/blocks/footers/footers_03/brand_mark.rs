use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct FernwickMark {
    key: Key,
    look: Option<Look>,
}

component!(FernwickMark);
ndekoui_gpui::default_new!(FernwickMark);

#[allow(dead_code)]
impl FernwickMark {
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

impl RenderOnce for FernwickMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([Look::new().size_6().flex_shrink_0(), caller_looks]);
        paint::vector(24.0, 24.0)
            .look(look)
            .data("aria-hidden", true)
            .shape(
                paint::rect(0.0, 0.0, 24.0, 24.0, 7.0)
                    .look(Look::new().fill(theme().primary)),
            )
            .shape(
                paint::path(
                        "M8.5 6h7A2.5 2.5 0 0 1 18 8.5v5a2.5 2.5 0 0 1-2.5 2.5H11l-3 2.5V16a2 2 0 0 1-2-2V8.5A2.5 2.5 0 0 1 8.5 6Z",
                    )
                    .look(Look::new().fill(white())),
            )
            .shape(
                paint::path("M9.5 10h5M9.5 12.5h3")
                    .look(
                        cn([
                            Look::new().stroke_width(px(1.5)),
                            Look::new().stroke(theme().primary),
                        ]),
                    )
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}
