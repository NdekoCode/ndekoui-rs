use ndekoui_gpui::aria_date_field::Label;
use ndekoui_gpui::prelude::*;

use crate::components::ui::datefield_rac::{DateInput, TimeField};
use crate::components::ui::label::label_recipe;

pub struct Input37 {
    key: Key,
}

component!(Input37);
ndekoui_gpui::default_new!(Input37);

#[allow(dead_code)]
impl Input37 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input37 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TimeField::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(Label::new().look(label_recipe()).child("Meeting time"))
            .child(DateInput::new())
    }
}
