use ndekoui_gpui::aria_date_field::Label;
use ndekoui_gpui::prelude::*;

use crate::components::ui::datefield_rac::{DateField, DateInput};
use crate::components::ui::label::label_recipe;

pub struct Input36 {
    key: Key,
}

component!(Input36);
ndekoui_gpui::default_new!(Input36);

#[allow(dead_code)]
impl Input36 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input36 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DateField::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(Label::new().look(label_recipe()).child("Start date"))
            .child(DateInput::new())
    }
}
