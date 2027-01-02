use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea17 {
    key: Key,
}

component!(Textarea17);
ndekoui_gpui::default_new!(Textarea17);

#[allow(dead_code)]
impl Textarea17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Meeting notes"))
            .child(
                Textarea::new()
                    .look(Look::new().h_24())
                    .id(id)
                    .placeholder("Decisions, owners and next steps"),
            )
    }
}
