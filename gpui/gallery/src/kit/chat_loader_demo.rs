use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_loader::{Loader, LoaderVariant};

pub struct LoaderDemo {
    key: Key,
}

component!(LoaderDemo);
ndekoui_gpui::default_new!(LoaderDemo);

#[allow(dead_code)]
impl LoaderDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LoaderDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_center().gap_6())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_6())
                    .child(
                        Loader::new()
                            .variant(LoaderVariant::Spinner)
                            .text("Loading"),
                    )
                    .child(
                        Loader::new()
                            .variant(LoaderVariant::Dots)
                            .text("Waiting for a reply"),
                    )
                    .child(
                        Loader::new()
                            .variant(LoaderVariant::Pulse)
                            .text("Connecting"),
                    )
                    .child(Loader::new().variant(LoaderVariant::Bars).text("Listening")),
            )
            .child(Loader::new().variant(LoaderVariant::Text).text("Thinking"))
    }
}
