use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input04 {
    key: Key,
}

component!(Input04);
ndekoui_gpui::default_new!(Input04);

#[allow(dead_code)]
impl Input04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(FieldLabel::new().child("Backup email"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Optional"),
                    ),
            )
            .child(Input::new().r#type("email").placeholder("you@example.com"))
    }
}
