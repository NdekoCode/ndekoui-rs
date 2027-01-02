use std::collections::BTreeMap;

use ndekoui_gpui::icons::DownloadIcon;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::data::{INVOICES, Invoice, InvoiceStatus};
use super::session::{DownloadStatus, download_status_of};
use super::settings_frame::surface_look;

const DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

pub fn dollars_of(amount: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &DOLLARS);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn download_labels() -> MorphLabels {
    MorphLabels::new("Download", "Preparing", "Downloaded")
}

fn morph_of(status: DownloadStatus) -> MorphState {
    match status {
        DownloadStatus::Idle => MorphState::Idle,
        DownloadStatus::Busy => MorphState::Busy,
        DownloadStatus::Done => MorphState::Done,
    }
}

fn status_label_of(status: InvoiceStatus) -> &'static str {
    match status {
        InvoiceStatus::Paid => "Paid",
        InvoiceStatus::Refunded => "Refunded",
    }
}

fn status_variant_of(status: InvoiceStatus) -> BadgeVariant {
    match status {
        InvoiceStatus::Paid => BadgeVariant::Success,
        InvoiceStatus::Refunded => BadgeVariant::Secondary,
    }
}

fn download_label_of(status: DownloadStatus, invoice_id: &str) -> String {
    let labels = download_labels();
    let words = labels.of(morph_of(status));
    format!("{words} {invoice_id}")
}

struct InvoiceRow {
    key: Key,
    invoice: Invoice,
    status: DownloadStatus,
    pressed: Option<&'static str>,
    on_download: EventHandler<Invoice>,
}

component!(InvoiceRow);

impl InvoiceRow {
    #[track_caller]
    pub fn new(invoice: Invoice, status: DownloadStatus) -> Self {
        Self {
            key: Key::here(),
            invoice,
            status,
            pressed: None,
            on_download: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_download(mut self, on_download: impl Fn(Invoice) + 'static) -> Self {
        self.on_download = Callback::new(on_download);
        self
    }
}

impl RenderOnce for InvoiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            invoice,
            status,
            pressed,
            on_download,
            ..
        } = self;

        let id = invoice.id;
        let label = download_label_of(status, id);
        let press_key = format!("download-{id}");
        let is_pressed = pressed == Some(press_key.as_str());
        let download_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_pressed),
        ]);
        let amount = dollars_of(invoice.amount);
        let status_label = status_label_of(invoice.status);
        TableRow::new()
            .child(
                TableCell::new()
                    .look(Look::new().pl_4().whitespace_nowrap())
                    .child(invoice.date),
            )
            .child(
                TableCell::new()
                    .look(
                        Look::new()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(id),
            )
            .child(
                TableCell::new()
                    .look(Look::new().text_right().tabular())
                    .child(amount),
            )
            .child(
                TableCell::new().child(
                    Badge::new()
                        .variant(status_variant_of(invoice.status))
                        .child(status_label),
                ),
            )
            .child(
                TableCell::new()
                    .look(Look::new().pr_2().text_right())
                    .child(
                        MorphButton::new()
                            .look(download_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .state(morph_of(status))
                            .labels(download_labels())
                            .idle_icon(move || DownloadIcon::new().into_any_element())
                            .aria_label(label)
                            .on_click(move |_| on_download.call(invoice)),
                    ),
            )
    }
}

pub struct Invoices {
    key: Key,
    downloads: BTreeMap<&'static str, DownloadStatus>,
    pressed: Option<&'static str>,
    on_download: EventHandler<Invoice>,
}

component!(Invoices);
ndekoui_gpui::default_new!(Invoices);

#[allow(dead_code)]
impl Invoices {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            downloads: Default::default(),
            pressed: None,
            on_download: Callback::new(|_| {}),
        }
    }

    pub fn downloads(mut self, downloads: BTreeMap<&'static str, DownloadStatus>) -> Self {
        self.downloads = downloads;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_download(mut self, on_download: impl Fn(Invoice) + 'static) -> Self {
        self.on_download = Callback::new(on_download);
        self
    }
}

impl RenderOnce for Invoices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            downloads,
            pressed,
            on_download,
            ..
        } = self;

        let own_surface_look = cn([surface_look(), Look::new().overflow_hidden()]);
        div().look(own_surface_look).child(
            Table::new()
                .look(Look::new().min_w(rems(30.0)))
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
                            .child(TableHead::new().look(Look::new().pl_4()).child("Date"))
                            .child(TableHead::new().child("Invoice"))
                            .child(
                                TableHead::new()
                                    .look(Look::new().text_right())
                                    .child("Amount"),
                            )
                            .child(TableHead::new().child("Status"))
                            .child(
                                TableHead::new()
                                    .look(Look::new().pr_4().text_right())
                                    .child(div().look(Look::new().sr_only()).child("Download")),
                            ),
                    ),
                )
                .child(TableBody::new().children(INVOICES.iter().map(|invoice| {
                    InvoiceRow::new(*invoice, download_status_of(&downloads, invoice.id))
                        .key(invoice.id)
                        .pressed(pressed)
                        .on_download({
                            let on_download = on_download.clone();
                            move |event| on_download.call(event)
                        })
                }))),
        )
    }
}
