use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::data::{INVOICE, InvoiceLine, MediaId, PAYMENTS, REMINDERS};

fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(12.0), black().opacity(0.12))
                .blur_radius(px(32.0))
                .spread_radius(px(-16.0)),
        ])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn amount_of(value: i32) -> String {
    amount_format(f64::from(value))
}

fn line_total_of(line: &InvoiceLine) -> i32 {
    line.hours * line.rate
}

fn invoice_total_of(lines: &[InvoiceLine]) -> i32 {
    let mut total = 0;
    for line in lines.iter() {
        total += line_total_of(line);
    }
    total
}

fn hours_label_of(hours: i32) -> String {
    if hours == 1 {
        return "1 hour".to_string();
    }
    format!("{hours} hours")
}

fn media_by_id_entry_of(media_by_id_entry: MediaId) -> AnyElement {
    match media_by_id_entry {
        MediaId::Invoice => InvoiceMedia::new().into_any_element(),
        MediaId::Reminders => RemindersMedia::new().into_any_element(),
        MediaId::Payments => PaymentsMedia::new().into_any_element(),
    }
}

fn amount_format(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

struct InvoiceMedia {
    key: Key,
}

component!(InvoiceMedia);

impl InvoiceMedia {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InvoiceMedia {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let total = invoice_total_of(INVOICE.lines);
        let look = cn([
            surface_look(),
            Look::new()
                .flex()
                .w_full()
                .max_w_96()
                .flex_col()
                .gap_4()
                .p_5(),
        ]);
        let text = amount_of(total);
        div()
            .look(look)
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(INVOICE.client),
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
                                    .child(format!("{}, {}", INVOICE.number, INVOICE.period)),
                            ),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(BadgeVariant::Secondary)
                            .child(INVOICE.status),
                    ),
            )
            .child(
                html::table()
                    .look(Look::new().w_full().text_size(px(13.0)))
                    .child(
                        html::caption()
                            .look(Look::new().sr_only())
                            .child("Invoice lines"),
                    )
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .pb_2()
                                                .text_left()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Task"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .pb_2()
                                                .text_right()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Amount"),
                                ),
                        ),
                    )
                    .child(
                        html::table_part().children(INVOICE.lines.iter().map(|line| {
                            let line_total = line_total_of(line);
                            html::table_row()
                                .key(line.description)
                                .look(
                                    Look::new()
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .last(|look| look.border_b_0()),
                                )
                                .child(
                                    html::table_cell()
                                        .look(Look::new().py_2())
                                        .child(
                                            div().look(Look::new().block()).child(line.description),
                                        )
                                        .child(
                                            html::inline()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .min_h_5()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(hours_label_of(line.hours))
                                                .child(" at ")
                                                .child(amount_of(line.rate)),
                                        ),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .justify_start()
                                                .py_2()
                                                .text_right()
                                                .tabular(),
                                        )
                                        .child(amount_of(line_total)),
                                )
                                .into_any_element()
                        })),
                    )
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(Look::new().hairline_t().border_color(theme().border))
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .pt_3()
                                                .text_left()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Total"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .pt_3()
                                                .text_right()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .tabular(),
                                        )
                                        .child(text),
                                ),
                        ),
                    ),
            )
    }
}

struct RemindersMedia {
    key: Key,
}

component!(RemindersMedia);

impl RemindersMedia {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for RemindersMedia {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            surface_look(),
            Look::new()
                .flex()
                .w_full()
                .max_w_96()
                .flex_col()
                .gap_1()
                .p_2(),
        ]);
        div()
            .look(look)
            .role(Role::List)
            .children(REMINDERS.iter().map(|reminder| {
                div()
                    .id(reminder.title)
                    .look(Look::new().flex().items_center().gap_3().p_2p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_8()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child((reminder.icon).draw().into_any_element()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(reminder.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(reminder.date),
                            ),
                    )
                    .child(
                        Chip::new()
                            .color(css_color(reminder.color))
                            .child(reminder.status),
                    )
            }))
    }
}

struct PaymentsMedia {
    key: Key,
}

component!(PaymentsMedia);

impl PaymentsMedia {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PaymentsMedia {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let latest = &PAYMENTS[0];
        let look = cn([surface_look(), Look::new().flex().flex_col().gap_1().p_2()]);
        let text = amount_of(latest.amount);
        div()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .max_w_96()
                    .pt_10()
                    .sm(|look| look.pt_0()),
            )
            .child(
                div()
                    .look(look)
                    .role(Role::List)
                    .children(PAYMENTS.iter().map(|payment| {
                        div()
                            .id(payment.invoice)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .p_2p5(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(payment.client),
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
                                            .child(payment.invoice),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_shrink_0()
                                            .flex_col()
                                            .items_end()
                                            .gap_1(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_size(px(13.0)).tabular())
                                            .child(amount_of(payment.amount)),
                                    )
                                    .child(
                                        Chip::new()
                                            .color(css_color(payment.color))
                                            .child(payment.status),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .surface_raised()
                            .absolute()
                            .top_neg_2()
                            .right_0()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .rounded(theme().radius_xl)
                            .py_2()
                            .pl_2()
                            .pr_3p5()
                            .sm(|look| look.top_neg_6().right_neg_4()),
                    )
                    .child(
                        StatusOrb::new()
                            .look(
                                Look::new()
                                    .descendants("span", |look| look.animate(Animation::None)),
                            )
                            .tone(StatusOrbTone::Success)
                            .size(StatusOrbSize::Sm),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(text)
                            .child(" received"),
                    ),
            )
    }
}

pub struct FeatureMedia {
    key: Key,
    id: MediaId,
}

component!(FeatureMedia);

#[allow(dead_code)]
impl FeatureMedia {
    #[track_caller]
    pub fn new(id: MediaId) -> Self {
        Self {
            key: Key::here(),
            id,
        }
    }
}

impl RenderOnce for FeatureMedia {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.025))
                    .flex()
                    .min_h_72()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_2xl)
                    .p_4()
                    .sm(|look| look.p_10()),
            )
            .data("aria-hidden", true)
            .child(media_by_id_entry_of(id))
    }
}
