use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox01 {
    key: Key,
}

component!(Checkbox01);
ndekoui_gpui::default_new!(Checkbox01);

#[allow(dead_code)]
impl Checkbox01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(Checkbox::new().id(id.clone()))
            .child(Label::new().r#for(id).child("Remember me"))
    }
}
