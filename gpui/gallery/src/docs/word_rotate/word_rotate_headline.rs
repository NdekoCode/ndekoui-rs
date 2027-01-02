use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_rotate::WordRotate;

const DOCUMENTS: [&str; 4] = [
    "release notes",
    "weekly updates",
    "design reviews",
    "onboarding guides",
];

pub struct WordRotateHeadline {
    key: Key,
}

component!(WordRotateHeadline);
ndekoui_gpui::default_new!(WordRotateHeadline);

#[allow(dead_code)]
impl WordRotateHeadline {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRotateHeadline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let documents = DOCUMENTS.map(str::to_string);

        html::inline()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .text_center()
                    .text_2xl()
                    .line_height(rems(2.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .balance()
                    .sm(|look| look.text_3xl().line_height(rems(2.25))),
            )
            .child("Write ")
            .child(
                WordRotate::new()
                    .look(Look::new().text_color(theme().primary_ink))
                    .words(documents.to_vec())
                    .accessible_text(
                        "release notes, weekly updates, design reviews and onboarding guides",
                    ),
            )
            .child(" people finish reading")
    }
}
