use ndekoui_gpui::aria_date_field::{Granularity, HourCycle, Label};
use ndekoui_gpui::prelude::*;

use crate::components::ui::datefield_rac::{DateField, DateInput};
use crate::components::ui::label::label_recipe;

pub struct Input40 {
    key: Key,
}

component!(Input40);
ndekoui_gpui::default_new!(Input40);

#[allow(dead_code)]
impl Input40 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input40 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DateField::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .granularity(Granularity::Minute)
            .hour_cycle(HourCycle::TwentyFour)
            .child(Label::new().look(label_recipe()).child("Publish at"))
            .child(DateInput::new())
    }
}
