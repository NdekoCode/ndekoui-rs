use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

pub struct Switch03 {
    key: Key,
}

component!(Switch03);
ndekoui_gpui::default_new!(Switch03);

#[allow(dead_code)]
impl Switch03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .var("primary", theme().success)
                    .var("ring", theme().success),
            )
            .child(Switch::new().id(id.clone()).default_checked(true))
            .child(
                Label::new()
                    .look(Look::new().sr_only())
                    .r#for(id)
                    .child("Accept new orders"),
            )
    }
}
