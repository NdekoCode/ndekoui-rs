use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox10 {
    key: Key,
}

component!(Checkbox10);
ndekoui_gpui::default_new!(Checkbox10);

#[allow(dead_code)]
impl Checkbox10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2(),
            )
            .child(Checkbox::new().look(Look::new().order(1)).id(id.clone()))
            .child(Label::new().r#for(id).child("Show completed tasks"))
    }
}
