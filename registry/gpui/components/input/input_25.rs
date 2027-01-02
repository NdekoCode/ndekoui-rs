use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

pub struct Input25 {
    key: Key,
}

component!(Input25);
ndekoui_gpui::default_new!(Input25);

#[allow(dead_code)]
impl Input25 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input25 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Search"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_10())
                            .r#type("search")
                            .placeholder("Search docs"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .flex()
                                    .items_center()
                                    .pr_1p5(),
                            )
                            .child(Kbd::new().child("⌘K")),
                    ),
            )
    }
}
