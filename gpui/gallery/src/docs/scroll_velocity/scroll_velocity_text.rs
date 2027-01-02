use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_velocity::{
    ScrollVelocity, ScrollVelocityDirection, ScrollVelocityRow,
};

const FIRST_ROW: [&str; 3] = ["Plan the week", "Write it down", "Ship on Friday"];

const SECOND_ROW: [&str; 3] = ["Review in pairs", "Keep the notes", "Start again"];

fn phrase_item(phrase: &'static str) -> AnyElement {
    div()
        .id(phrase)
        .look(Look::new().flex().items_center().gap_8().pr_8())
        .child(div().child(phrase))
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.15))
                    .size_2()
                    .rounded_full(),
            ),
        )
        .into_any_element()
}

pub struct ScrollVelocityText {
    key: Key,
}

component!(ScrollVelocityText);
ndekoui_gpui::default_new!(ScrollVelocityText);

#[allow(dead_code)]
impl ScrollVelocityText {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollVelocityText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ScrollVelocity::new()
            .look(Look::new().w_full().gap_2().py_10())
            .child(
                ScrollVelocityRow::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(rems(2.25))
                            .line_height(rems(2.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .sm(|look| look.text_size(rems(3.75)).line_height(relative(1.0))),
                    )
                    .gap(0.0)
                    .content(move || FIRST_ROW.into_iter().map(phrase_item).collect()),
            )
            .child(
                ScrollVelocityRow::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(rems(2.25))
                            .line_height(rems(2.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .sm(|look| look.text_size(rems(3.75)).line_height(relative(1.0))),
                    )
                    .gap(0.0)
                    .direction(ScrollVelocityDirection::Right)
                    .content(move || SECOND_ROW.into_iter().map(phrase_item).collect()),
            )
    }
}
