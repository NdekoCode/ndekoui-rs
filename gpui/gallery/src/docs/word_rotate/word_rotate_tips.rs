use ndekoui_gpui::icons::LightbulbIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_rotate::{WordRotate, WordRotateDirection};

const TIPS: [&str; 4] = [
    "Press N to start a new note",
    "Drag a card to change its status",
    "Type @ to mention a teammate",
    "Press / to search every project",
];

const SPOKEN_TIPS: &str = "Tips: press N to start a new note, drag a card to change its status, type @ to mention a teammate, press / to search every project";

pub struct WordRotateTips {
    key: Key,
}

component!(WordRotateTips);
ndekoui_gpui::default_new!(WordRotateTips);

#[allow(dead_code)]
impl WordRotateTips {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRotateTips {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let tips = TIPS.map(str::to_string);

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_96()
                    .items_center()
                    .gap_2p5()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                LightbulbIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .text_size(px(13.0)),
                    )
                    .child(
                        WordRotate::new()
                            .words(tips.to_vec())
                            .interval(4.0)
                            .direction(WordRotateDirection::Down)
                            .accessible_text(SPOKEN_TIPS),
                    ),
            )
    }
}
