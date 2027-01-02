use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea09 {
    key: Key,
}

component!(Textarea09);
ndekoui_gpui::default_new!(Textarea09);

#[allow(dead_code)]
impl Textarea09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .group("group")
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_2(),
            )
            .child(
                Label::new()
                    .look(Look::new().group_data("group", "has-disabled", |look| look.opacity(0.5)))
                    .r#for(id.clone())
                    .child("Comment"),
            )
            .child(
                Textarea::new()
                    .id(id)
                    .disabled(true)
                    .placeholder("Comments are closed"),
            )
    }
}
