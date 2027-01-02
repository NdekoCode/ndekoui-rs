use ndekoui_gpui::prelude::*;

use crate::components::core::lens::Lens;

pub struct LensImage {
    key: Key,
}

component!(LensImage);
ndekoui_gpui::default_new!(LensImage);

#[allow(dead_code)]
impl LensImage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LensImage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(28.0)).p_4())
            .child(
                Lens::new()
                    .zoom(2.5)
                    .label("Magnifier over a landscape at dusk")
                    .content(move || {
                        img("/images/scenes/scene-05.svg")
                            .look(
                                Look::new()
                                    .aspect_ratio(3.0 / 2.0)
                                    .w_full()
                                    .object_fit(ObjectFit::Cover),
                            )
                            .aria_label("Flat landscape of hills under a low sun")
                    }),
            )
    }
}
