use ndekoui_gpui::icons::CreditCardIcon;
use ndekoui_gpui::payment_inputs::use_payment_inputs;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn card_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .flex()
        .w_8()
        .items_center()
        .justify_center()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

pub struct Input48 {
    key: Key,
}

component!(Input48);
ndekoui_gpui::default_new!(Input48);

#[allow(dead_code)]
impl Input48 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input48 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let number_id = format!("{id}-number");
        let payment = use_payment_inputs(window, cx);
        let attributes = payment.card_number_attributes(&number_id);
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Card number"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pl_8().tabular())
                            .id(number_id)
                            .when_some(payment.card_number(), |parent, value| parent.value(value))
                            .on_input(move |event| payment.change_card_number(event))
                            .placeholder(payment.card_number_placeholder())
                            .attributes(attributes),
                    )
                    .child(
                        div()
                            .look(card_icon_look())
                            .child(CreditCardIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}
