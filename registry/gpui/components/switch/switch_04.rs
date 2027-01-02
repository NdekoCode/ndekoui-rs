use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

pub struct Switch04 {
    key: Key,
}

component!(Switch04);
ndekoui_gpui::default_new!(Switch04);

#[allow(dead_code)]
impl Switch04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Switch::new().id(id.clone()).disabled(true))
            .child(
                Label::new()
                    .look(Look::new().sr_only())
                    .r#for(id)
                    .child("Single sign-on"),
            )
    }
}
