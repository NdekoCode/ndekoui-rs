use ndekoui_gpui::prelude::*;

use crate::components::blocks::dashboards_01::Dashboards01;
use crate::components::core::safari::{Safari, SafariMode};

pub struct SafariBlock {
    key: Key,
}

component!(SafariBlock);
ndekoui_gpui::default_new!(SafariBlock);

#[allow(dead_code)]
impl SafariBlock {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SafariBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_10())
            .child(
                Safari::new()
                    .url("app.tidewell.studio/overview")
                    .mode(SafariMode::Simple)
                    .aspect_ratio(1.6)
                    .label("The Tidewell Studio overview in a browser")
                    .child(Dashboards01::new()),
            )
    }
}
