use ndekoui_gpui::payment_inputs::use_payment_inputs;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input49 {
    key: Key,
}

component!(Input49);
ndekoui_gpui::default_new!(Input49);

#[allow(dead_code)]
impl Input49 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input49 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let expiry_id = format!("{id}-expiry");
        let payment = use_payment_inputs(window, cx);
        let attributes = payment.expiry_date_attributes(&expiry_id);
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Expiry date"))
            .child(
                Input::new()
                    .look(Look::new().tabular())
                    .id(expiry_id)
                    .when_some(payment.expiry_date(), |parent, value| parent.value(value))
                    .on_input({
                        let payment = payment.clone();
                        move |event| payment.change_expiry_date(event)
                    })
                    .on_key_down(move |event| payment.leave_expiry_date(event))
                    .placeholder(payment.expiry_date_placeholder())
                    .attributes(attributes),
            )
    }
}
