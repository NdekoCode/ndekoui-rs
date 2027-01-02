use ndekoui_gpui::payment_inputs::use_payment_inputs;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input50 {
    key: Key,
}

component!(Input50);
ndekoui_gpui::default_new!(Input50);

#[allow(dead_code)]
impl Input50 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input50 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let cvc_id = format!("{id}-cvc");
        let payment = use_payment_inputs(window, cx);
        let attributes = payment.cvc_attributes(&cvc_id);
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Security code"))
            .child(
                Input::new()
                    .look(Look::new().tabular())
                    .id(cvc_id)
                    .when_some(payment.cvc(), |parent, value| parent.value(value))
                    .on_input({
                        let payment = payment.clone();
                        move |event| payment.change_cvc(event)
                    })
                    .on_key_down(move |event| payment.leave_cvc(event))
                    .placeholder(payment.cvc_placeholder())
                    .attributes(attributes),
            )
    }
}
