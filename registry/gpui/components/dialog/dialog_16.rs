use ndekoui_gpui::icons::WalletIcon;
use ndekoui_gpui::payment_inputs::use_payment_inputs;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

use super::parts::card_mark::CardMark;

fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

pub struct Dialog16 {
    key: Key,
}

component!(Dialog16);
ndekoui_gpui::default_new!(Dialog16);

#[allow(dead_code)]
impl Dialog16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let name_id = format!("{id}-name");
        let number_id = format!("{id}-number");
        let expiry_id = format!("{id}-expiry");
        let cvc_id = format!("{id}-cvc");
        let default_id = format!("{id}-default");
        let payment = use_payment_inputs(window, cx);
        let card_number_attributes = payment.card_number_attributes(&number_id);
        let expiry_date_attributes = payment.expiry_date_attributes(&expiry_id);
        let cvc_attributes = payment.cvc_attributes(&cvc_id);
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        Dialog::new()
            .child(DialogTrigger::new().look(look).child("Update card"))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                div()
                                    .look(icon_tile_look())
                                    .data("aria-hidden", true)
                                    .child(WalletIcon::new().look(Look::new().size_5())),
                            )
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Update your card"))
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "The new card replaces the Visa ending in 4242 for the next invoices.",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        div()
                                            .look(Look::new().grid().gap_2())
                                            .child(
                                                Label::new().r#for(name_id.clone()).child("Name on card"),
                                            )
                                            .child(
                                                Input::new()
                                                    .id(name_id)
                                                    .placeholder("Amara Okafor")
                                                    .required(true),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().grid().gap_2())
                                            .child(
                                                Label::new().r#for(number_id.clone()).child("Card number"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().relative())
                                                    .child(
                                                        Input::new()
                                                            .look(Look::new().peer("peer").pr_9())
                                                            .id(number_id)
                                                            .when_some(
                                                                payment.card_number(),
                                                                |parent, value| parent.value(value),
                                                            )
                                                            .on_input({
                                                                let payment = payment.clone();
                                                                move |event| payment.change_card_number(event)
                                                            })
                                                            .on_mounted({
                                                                let payment = payment.clone();
                                                                move |_| payment.mount_card_number()
                                                            })
                                                            .placeholder(payment.card_number_placeholder())
                                                            .attributes(card_number_attributes),
                                                    )
                                                    .child(
                                                        CardMark::new()
                                                            .when_some(
                                                                payment.card_type(),
                                                                |parent, card_type| parent.card_type(card_type),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().gap_4())
                                            .child(
                                                div()
                                                    .look(Look::new().grid().flex_1().gap_2())
                                                    .child(
                                                        Label::new().r#for(expiry_id.clone()).child("Expiry date"),
                                                    )
                                                    .child(
                                                        Input::new()
                                                            .look(Look::new())
                                                            .id(expiry_id)
                                                            .when_some(
                                                                payment.expiry_date(),
                                                                |parent, value| parent.value(value),
                                                            )
                                                            .on_input({
                                                                let payment = payment.clone();
                                                                move |event| payment.change_expiry_date(event)
                                                            })
                                                            .on_key_down({
                                                                let payment = payment.clone();
                                                                move |event| payment.leave_expiry_date(event)
                                                            })
                                                            .on_mounted({
                                                                let payment = payment.clone();
                                                                move |_| payment.mount_expiry_date()
                                                            })
                                                            .placeholder(payment.expiry_date_placeholder())
                                                            .attributes(expiry_date_attributes),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().grid().flex_1().gap_2())
                                                    .child(Label::new().r#for(cvc_id.clone()).child("CVC"))
                                                    .child(
                                                        Input::new()
                                                            .look(Look::new())
                                                            .id(cvc_id)
                                                            .when_some(
                                                                payment.cvc(),
                                                                |parent, value| parent.value(value),
                                                            )
                                                            .on_input({
                                                                let payment = payment.clone();
                                                                move |event| payment.change_cvc(event)
                                                            })
                                                            .on_key_down({
                                                                let payment = payment.clone();
                                                                move |event| payment.leave_cvc(event)
                                                            })
                                                            .on_mounted(move |_| payment.mount_cvc())
                                                            .placeholder(payment.cvc_placeholder())
                                                            .attributes(cvc_attributes),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(Checkbox::new().id(default_id.clone()))
                                    .child(
                                        Label::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .r#for(default_id)
                                            .child("Use it as the default payment method"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .r#type("button")
                                    .size(ButtonSize::Lg)
                                    .child("Update card"),
                            ),
                    ),
            )
    }
}
