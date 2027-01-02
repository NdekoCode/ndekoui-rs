use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

pub struct SwitchDemo {
    key: Key,
}

component!(SwitchDemo);
ndekoui_gpui::default_new!(SwitchDemo);

#[allow(dead_code)]
impl SwitchDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SwitchDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                Label::new()
                    .child(Switch::new().default_checked(true))
                    .child("Show weekends"),
            )
            .child(
                Label::new()
                    .child(Switch::new())
                    .child("Send a daily digest"),
            )
            .child(
                Label::new()
                    .child(Switch::new().disabled(true))
                    .child("Share with guests"),
            )
    }
}
