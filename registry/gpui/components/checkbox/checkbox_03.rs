use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox03 {
    key: Key,
}

component!(Checkbox03);
ndekoui_gpui::default_new!(Checkbox03);

#[allow(dead_code)]
impl Checkbox03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox03 {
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
            .child(Checkbox::new().id(id.clone()).default_checked(true))
            .child(Label::new().r#for(id).child("Mark invoice as paid"))
    }
}
