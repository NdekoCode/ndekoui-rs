use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::in_dark;

use crate::components::core::safari::Safari;

pub struct SafariDark {
    key: Key,
}

component!(SafariDark);
ndekoui_gpui::default_new!(SafariDark);

#[allow(dead_code)]
impl SafariDark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SafariDark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(42.0)).px_4().py_10())
            .child(in_dark(
                Safari::new()
                    .url("tidewell.studio/night-shift")
                    .image_src("/images/scenes/scene-07.svg")
                    .label("The Night shift page of Tidewell Studio in a dark browser"),
            ))
    }
}
