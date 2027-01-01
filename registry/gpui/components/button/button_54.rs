use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

pub struct Button54 {
    key: Key,
}

component!(Button54);
ndekoui_gpui::default_new!(Button54);

#[allow(dead_code)]
impl Button54 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button54 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .look(Look::new().h_auto().gap_4().px_5().py_3().text_left())
            .variant(ButtonVariant::Outline)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(div().child("Talent Agency"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_weight(FontWeight::NORMAL)
                                    .whitespace_normal(),
                            )
                            .child("Matches for your roster"),
                    ),
            )
            .child(
                ChevronRightIcon::new().look(
                    Look::new()
                        .opacity(0.6)
                        .transition(Moves::MOVE, 150, Curve::Default)
                        .group_hover("button", |look| look.translate_x(rems(0.125))),
                ),
            )
    }
}
