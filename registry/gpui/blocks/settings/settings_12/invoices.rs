use gpui::Role;
use ndekoui_gpui::icons::{CreditCardIcon, DownloadIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Billing, Invoice, Standing, money_of};

fn badge_of(standing: Standing) -> (BadgeVariant, &'static str) {
    match standing {
        Standing::Paid => (BadgeVariant::Success, "Paid"),
        Standing::Failed => (BadgeVariant::Destructive, "Card refused"),
        Standing::Retrying => (BadgeVariant::Secondary, "Trying again"),
    }
}

pub struct FailedNotice {
    key: Key,
    invoice: Invoice,
    billing: Signal<Billing>,
}

component!(FailedNotice);

#[allow(dead_code)]
impl FailedNotice {
    #[track_caller]
    pub fn new(invoice: Invoice, billing: Signal<Billing>) -> Self {
        Self {
            key: Key::here(),
            invoice,
            billing,
        }
    }
}

impl RenderOnce for FailedNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            invoice, billing, ..
        } = self;

        let billing = billing;
        let is_retrying = invoice.standing == Standing::Retrying;
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.1))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3(),
            )
            .role(Role::Status)
            .child(
                TriangleAlertIcon::new().look(
                    Look::new()
                        .text_color(theme().destructive_ink)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(Look::new().min_w_48().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("The card refused {}", money_of(invoice.cents))),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!(
                                "Invoice {}, {}. Your work stays open until 5 January.",
                                invoice.number, invoice.date
                            )),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .disabled(is_retrying)
                    .on_click(move |_| billing.write().retry())
                    .child(CreditCardIcon::new())
                    .map(|parent| {
                        if is_retrying {
                            return parent.child("Trying again");
                        }
                        parent.child("Try the card again")
                    }),
            )
    }
}

pub struct InvoiceRow {
    key: Key,
    invoice: Invoice,
}

component!(InvoiceRow);

#[allow(dead_code)]
impl InvoiceRow {
    #[track_caller]
    pub fn new(invoice: Invoice) -> Self {
        Self {
            key: Key::here(),
            invoice,
        }
    }
}

impl RenderOnce for InvoiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { invoice, .. } = self;

        let (variant, label) = badge_of(invoice.standing);
        let number = invoice.number;
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_2p5()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .whitespace_nowrap(),
                            )
                            .child(invoice.date),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(number.clone()),
                    ),
            )
            .child(Badge::new().variant(variant).child(label))
            .child(
                div()
                    .look(
                        Look::new()
                            .w_16()
                            .text_right()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()
                            .at_container(px(512.0), |look| look.w_20()),
                    )
                    .child(money_of(invoice.cents)),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Download invoice {number}"))
                    .on_click(move |_| {
                        toast::message(
                            "The invoice would download here",
                            ToastOptions::new().description(number.clone()),
                        );
                    })
                    .child(DownloadIcon::new()),
            )
    }
}
