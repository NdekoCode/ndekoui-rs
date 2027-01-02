use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableRow};

fn row_look() -> Look {
    Look::new()
        .children_look(|look| {
            look.border_color(theme().border)
                .not_last(|look| look.hairline_r())
        })
        .hover(|look| look.bg(transparent_black()))
}

fn key_cell_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .text_color(theme().foreground)
        .h_auto()
        .w_32()
        .py_2()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub struct Table09 {
    key: Key,
}

component!(Table09);
ndekoui_gpui::default_new!(Table09);

#[allow(dead_code)]
impl Table09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text = currency(1000.0);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .mx_auto()
                    .w_full()
                    .max_w(rems(32.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                Table::new().child(
                    TableBody::new()
                        .child(
                            TableRow::new()
                                .look(row_look())
                                .child(TableHead::new().look(key_cell_look()).child("Name"))
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2())
                                        .child("Kenji Watanabe"),
                                ),
                        )
                        .child(
                            TableRow::new()
                                .look(row_look())
                                .child(TableHead::new().look(key_cell_look()).child("Email"))
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2())
                                        .child("kenji.watanabe@example.com"),
                                ),
                        )
                        .child(
                            TableRow::new()
                                .look(row_look())
                                .child(TableHead::new().look(key_cell_look()).child("Location"))
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2())
                                        .child("Osaka, Japan"),
                                ),
                        )
                        .child(
                            TableRow::new()
                                .look(row_look())
                                .child(TableHead::new().look(key_cell_look()).child("Status"))
                                .child(TableCell::new().look(Look::new().py_2()).child(
                                    Badge::new().variant(BadgeVariant::Success).child("Active"),
                                )),
                        )
                        .child(
                            TableRow::new()
                                .look(row_look())
                                .child(TableHead::new().look(key_cell_look()).child("Balance"))
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2().tabular())
                                        .child(text),
                                ),
                        ),
                ),
            )
    }
}
