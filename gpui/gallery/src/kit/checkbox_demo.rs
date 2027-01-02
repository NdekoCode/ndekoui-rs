use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct CheckboxDemo {
    key: Key,
}

component!(CheckboxDemo);
ndekoui_gpui::default_new!(CheckboxDemo);

#[allow(dead_code)]
impl CheckboxDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CheckboxDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                Label::new()
                    .child(Checkbox::new().default_checked(true))
                    .child("Email me when a task is assigned"),
            )
            .child(
                Label::new()
                    .child(Checkbox::new())
                    .child("Include weekends in estimates"),
            )
            .child(
                Label::new()
                    .child(Checkbox::new().disabled(true).default_checked(true))
                    .child("Sync with my calendar"),
            )
    }
}
