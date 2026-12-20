use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::DownloadIcon;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::data::{INVOICES, Invoice, InvoiceStatus};
use super::session::{DownloadStatus, download_status_of};
use super::settings_frame::SURFACE;

const DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

/// An amount in dollars and cents, as `Intl.NumberFormat` writes it in USD.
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

/// The name follows the state of the button, so it always holds the words it shows.
fn download_label_of(status: DownloadStatus, invoice_id: &str) -> String {
    let labels = download_labels();
    let words = labels.of(morph_of(status));
    format!("{words} {invoice_id}")
}

#[component]
fn InvoiceRow(
    invoice: Invoice,
    status: DownloadStatus,
    #[props(!optional)] pressed: Option<&'static str>,
    on_download: EventHandler<Invoice>,
) -> Element {
    let id = invoice.id;
    let label = download_label_of(status, id);
    let press_key = format!("download-{id}");
    let is_pressed = pressed == Some(press_key.as_str());
    let download_class = cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)]);
    let amount = dollars_of(invoice.amount);
    let status_label = status_label_of(invoice.status);
    rsx! {
        TableRow {
            TableCell { class: "ps-4 whitespace-nowrap", "{invoice.date}" }
            TableCell { class: "font-mono text-xs", "{id}" }
            TableCell { class: "text-end tabular-nums", "{amount}" }
            TableCell {
                Badge { variant: status_variant_of(invoice.status), "{status_label}" }
            }
            TableCell { class: "pe-2 text-end",
                MorphButton {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    state: morph_of(status),
                    labels: download_labels(),
                    idle_icon: rsx! {
                        DownloadIcon {}
                    },
                    aria_label: label,
                    onclick: move |_| on_download.call(invoice),
                    class: download_class,
                }
            }
        }
    }
}

/// A wide table scrolls inside its own frame on a phone, never the page.
#[component]
pub fn Invoices(
    downloads: BTreeMap<&'static str, DownloadStatus>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_download: EventHandler<Invoice>,
) -> Element {
    let surface_class = cn(&[SURFACE, "overflow-hidden"]);
    rsx! {
        div { class: surface_class,
            Table { class: "min-w-[30rem]",
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        TableHead { class: "ps-4", "Date" }
                        TableHead { "Invoice" }
                        TableHead { class: "text-end", "Amount" }
                        TableHead { "Status" }
                        TableHead { class: "pe-4 text-end",
                            span { class: "sr-only", "Download" }
                        }
                    }
                }
                TableBody {
                    for invoice in INVOICES {
                        InvoiceRow {
                            key: "{invoice.id}",
                            invoice: *invoice,
                            status: download_status_of(&downloads, invoice.id),
                            pressed,
                            on_download,
                        }
                    }
                }
            }
        }
    }
}
