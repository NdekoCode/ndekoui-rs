use ndekoui_gpui::prelude::*;

use crate::components::core::text_loop::TextLoop;

pub struct TextLoopBasic {
    key: Key,
}

component!(TextLoopBasic);
ndekoui_gpui::default_new!(TextLoopBasic);

#[allow(dead_code)]
impl TextLoopBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextLoopBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = vec![
            div().child("Search projects").into_any_element(),
            div().child("Find a teammate").into_any_element(),
            div().child("Open a recent file").into_any_element(),
            div().child("Jump to settings").into_any_element(),
        ];

        TextLoop::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_size(px(13.0)),
            )
            .items(items)
    }
}
