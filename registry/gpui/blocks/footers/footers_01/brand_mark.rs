use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct LoomboardMark {
    key: Key,
    look: Option<Look>,
}

component!(LoomboardMark);
ndekoui_gpui::default_new!(LoomboardMark);

#[allow(dead_code)]
impl LoomboardMark {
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

impl RenderOnce for LoomboardMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([Look::new().size_6().flex_shrink_0(), caller_looks]);
        paint::vector(24.0, 24.0)
            .look(look)
            .data("aria-hidden", true)
            .shape(paint::rect(0.0, 0.0, 24.0, 24.0, 7.0).look(Look::new().fill(theme().primary)))
            .shape(paint::rect(6.0, 6.0, 3.0, 12.0, 1.5).look(Look::new().fill(white())))
            .shape(
                paint::rect(10.5, 6.0, 3.0, 8.0, 1.5).look(Look::new().fill(white().opacity(0.8))),
            )
            .shape(
                paint::rect(15.0, 6.0, 3.0, 10.0, 1.5).look(Look::new().fill(white().opacity(0.6))),
            )
    }
}
