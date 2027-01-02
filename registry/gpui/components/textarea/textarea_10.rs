use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea10 {
    key: Key,
}

component!(Textarea10);
ndekoui_gpui::default_new!(Textarea10);

#[allow(dead_code)]
impl Textarea10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .items_start()
                    .gap_2(),
            )
            .child(Label::new().r#for(id.clone()).child("Comment"))
            .child(Textarea::new().id(id).placeholder("Leave a comment"))
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .child("Send comment"),
            )
    }
}
