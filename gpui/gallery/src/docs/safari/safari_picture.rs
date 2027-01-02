use ndekoui_gpui::prelude::*;

use crate::components::core::safari::Safari;

pub struct SafariPicture {
    key: Key,
}

component!(SafariPicture);
ndekoui_gpui::default_new!(SafariPicture);

#[allow(dead_code)]
impl SafariPicture {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SafariPicture {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(42.0)).px_4().py_10())
            .child(
                Safari::new()
                    .url("https://tidewell.studio")
                    .image_src("/images/scenes/scene-04.svg")
                    .label("The Tidewell Studio home page in a browser"),
            )
    }
}
