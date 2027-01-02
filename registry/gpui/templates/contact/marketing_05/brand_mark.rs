use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct DriftdeskMark {
    key: Key,
}

component!(DriftdeskMark);
ndekoui_gpui::default_new!(DriftdeskMark);

#[allow(dead_code)]
impl DriftdeskMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DriftdeskMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(24.0, 24.0)
            .look(Look::new().size_6().flex_shrink_0())
            .data("aria-hidden", true)
            .shape(
                paint::rect(0.0, 0.0, 24.0, 24.0, 7.0)
                    .look(Look::new().fill(theme().primary)),
            )
            .shape(
                paint::path(
                        "M8 6.5h8A1.5 1.5 0 0 1 17.5 8v8a1.5 1.5 0 0 1-1.5 1.5H8A1.5 1.5 0 0 1 6.5 16V8A1.5 1.5 0 0 1 8 6.5Z",
                    )
                    .look(Look::new().fill(white().opacity(0.25))),
            )
            .shape(
                paint::path(
                        "M6.5 13h3.25l.9 1.5h2.7l.9-1.5h3.25v3a1.5 1.5 0 0 1-1.5 1.5H8A1.5 1.5 0 0 1 6.5 16Z",
                    )
                    .look(Look::new().fill(white())),
            )
            .shape(
                paint::path("M9.5 9.5h5")
                    .look(
                        cn([
                            Look::new().stroke_width(px(1.5)),
                            Look::new().stroke(white()),
                        ]),
                    )
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
    }
}
