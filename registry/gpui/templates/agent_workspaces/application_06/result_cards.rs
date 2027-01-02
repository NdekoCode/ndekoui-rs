use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileSpreadsheetIcon, ShareIcon};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::{FINANCE_TEAM, ResultKind, UNPAID, UNPAID_TOTAL};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .mt_2()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
        .starting(|look| look.scale(1.02).opacity(0.0))
}

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

const USD_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn usd_of(amount: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &USD_FORMAT);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

struct InvoicesCard {
    key: Key,
}

component!(InvoicesCard);

impl InvoicesCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InvoicesCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let hidden = UNPAID_TOTAL.count - UNPAID.len();
        let total = usd_of(UNPAID_TOTAL.usd);

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Unpaid invoices")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5().p_3().pb_1p5())
                    .child(
                        div()
                            .look(keycap_look())
                            .data("aria-hidden", true)
                            .child(FileSpreadsheetIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Unpaid invoices, March"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Kinshasa and Goma"),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().px_3())
                    .role(Role::List)
                    .aria_label("Largest unpaid invoices")
                    .children(UNPAID.iter().map(|invoice| {
                        div()
                            .id(invoice.customer)
                            .look(Look::new().flex().items_center().gap_2p5().py_1p5())
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_6())
                                    .seed(invoice.customer),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_col()
                                            .line_height(relative(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().truncate().text_size(px(13.0)))
                                            .child(invoice.customer),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!(
                                                "{}, {} days late",
                                                invoice.depot, invoice.days_late
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex_shrink_0()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(usd_of(invoice.amount_usd)),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .mt_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(format!("{hidden} more invoices")),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().tabular())
                            .child(format!("{} unpaid, ", UNPAID_TOTAL.count))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(total),
                            ),
                    ),
            )
    }
}

struct SharedCard {
    key: Key,
}

component!(SharedCard);

impl SharedCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SharedCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Shared list")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5().p_3().pb_1p5())
                    .child(
                        div()
                            .look(keycap_look())
                            .data("aria-hidden", true)
                            .child(ShareIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .font_family(MONO)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("unpaid-march.xlsx"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Shared with the finance team"),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Success)
                            .child("Can comment"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().px_3().pb_2())
                    .role(Role::List)
                    .aria_label("People with access")
                    .children(FINANCE_TEAM.iter().map(|person| {
                        div()
                            .id(person.name)
                            .look(Look::new().flex().items_center().gap_2p5().py_1p5())
                            .child(Avatar::new().look(Look::new().size_6()).seed(person.name))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0)),
                                    )
                                    .child(person.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(person.role),
                            )
                    })),
            )
    }
}

pub struct ResultCard {
    key: Key,
    kind: ResultKind,
}

component!(ResultCard);

#[allow(dead_code)]
impl ResultCard {
    #[track_caller]
    pub fn new(kind: ResultKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for ResultCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        if kind == ResultKind::Invoices {
            return InvoicesCard::new().into_any_element();
        }
        SharedCard::new().into_any_element()
    }
}
