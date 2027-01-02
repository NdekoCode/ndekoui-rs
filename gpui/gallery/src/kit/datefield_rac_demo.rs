use ndekoui_gpui::aria_date_field::Label as AriaLabel;
use ndekoui_gpui::date::use_today;
use ndekoui_gpui::prelude::*;

use crate::components::ui::datefield_rac::{DateField, DateInput, TimeField};
use crate::components::ui::label::label_recipe;

struct DateFields {
    key: Key,
}

component!(DateFields);

impl DateFields {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DateFields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_4())
            .child(
                DateField::new()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(AriaLabel::new().look(label_recipe()).child("Start date"))
                    .child(DateInput::new()),
            )
            .child(
                TimeField::new()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(AriaLabel::new().look(label_recipe()).child("Reminder time"))
                    .child(DateInput::new()),
            )
    }
}

pub struct DateFieldDemo {
    key: Key,
}

component!(DateFieldDemo);
ndekoui_gpui::default_new!(DateFieldDemo);

#[allow(dead_code)]
impl DateFieldDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DateFieldDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_today(window, cx);
        let is_known = today().is_some();
        if !is_known {
            return div()
                .look(Look::new().h(rems(7.5)).w_full().max_w_80())
                .into_any_element();
        }
        DateFields::new().into_any_element()
    }
}
