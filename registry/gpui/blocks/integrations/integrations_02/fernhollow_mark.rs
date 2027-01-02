use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

pub struct FernhollowMark {
    key: Key,
    look: Look,
}

component!(FernhollowMark);
ndekoui_gpui::default_new!(FernhollowMark);

#[allow(dead_code)]
impl FernhollowMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for FernhollowMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let looks = cn([Look::new().size_6().flex_shrink_0(), look]);

        paint::vector(24.0, 24.0)
            .look(cn([
                Look::new().using(|look, vars| look.fill(vars.current())),
                looks,
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::path("M12 20V5")
                    .look(cn([
                        Look::new().stroke_width(px(1.75)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
            .shape(paint::path("M12 16.2Q7.6 16.4 5.2 12.6Q9.7 12.3 12 16.2Z"))
            .shape(paint::path("M12 13.2Q16.4 13.4 18.8 9.6Q14.3 9.3 12 13.2Z"))
            .shape(paint::path("M12 10.2Q8.7 10.3 6.9 6.9Q10.3 6.7 12 10.2Z"))
            .shape(paint::path("M12 7.2Q14.9 7.3 16.3 3.9Q13.3 3.8 12 7.2Z"))
    }
}
