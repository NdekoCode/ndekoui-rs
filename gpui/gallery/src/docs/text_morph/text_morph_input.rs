use ndekoui_gpui::prelude::*;

use crate::components::core::text_morph::TextMorph;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;

pub struct TextMorphInput {
    key: Key,
}

component!(TextMorphInput);
ndekoui_gpui::default_new!(TextMorphInput);

#[allow(dead_code)]
impl TextMorphInput {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextMorphInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || "Craft".to_string());

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap_y_12(),
            )
            .child(
                TextMorph::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(rems(3.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .text(text()),
            )
            .child(
                Input::new()
                    .look(Look::new().w(px(174.0)))
                    .size(ControlSize::Lg)
                    .r#type("text")
                    .value(text())
                    .on_value_change(move |next: String| text.set(next))
                    .aria_label("Word to morph")
                    .placeholder("Type a word"),
            )
    }
}
