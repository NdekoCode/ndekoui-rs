use std::collections::BTreeMap;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::DownloadIcon;
use ndekoui_leptos::number_format::{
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
    downloads: Signal<BTreeMap<&'static str, DownloadStatus>>,
    pressed: Signal<Option<&'static str>>,
    on_download: Callback<Invoice>,
) -> impl IntoView {
    let id = invoice.id;
    let status =
        Signal::derive(move || downloads.with(|downloads| download_status_of(downloads, id)));
    let morph = Signal::derive(move || morph_of(status.get()));
    let label = move || download_label_of(status.get(), id);
    let press_key = format!("download-{id}");
    let download_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let amount = dollars_of(invoice.amount);
    view! {
        <TableRow>
            <TableCell class="ps-4 whitespace-nowrap">{invoice.date}</TableCell>
            <TableCell class="font-mono text-xs">{id}</TableCell>
            <TableCell class="text-end tabular-nums">{amount}</TableCell>
            <TableCell>
                <Badge variant=status_variant_of(invoice.status)>
                    {status_label_of(invoice.status)}
                </Badge>
            </TableCell>
            <TableCell class="pe-2 text-end">
                <MorphButton
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    state=morph
                    labels=download_labels()
                    idle_icon=|| view! { <DownloadIcon /> }
                    attr:aria-label=label
                    on_click=move |_| on_download.run(invoice)
                    class=download_class
                />
            </TableCell>
        </TableRow>
    }
}

/// A wide table scrolls inside its own frame on a phone, never the page.
#[component]
pub fn Invoices(
    downloads: Signal<BTreeMap<&'static str, DownloadStatus>>,
    pressed: Signal<Option<&'static str>>,
    on_download: Callback<Invoice>,
) -> impl IntoView {
    let surface_class = cn(&[SURFACE, "overflow-hidden"]);
    view! {
        <div class=surface_class>
            <Table class="min-w-[30rem]">
                <TableHeader>
                    <TableRow class="hover:bg-transparent">
                        <TableHead class="ps-4">"Date"</TableHead>
                        <TableHead>"Invoice"</TableHead>
                        <TableHead class="text-end">"Amount"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="pe-4 text-end">
                            <span class="sr-only">"Download"</span>
                        </TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {INVOICES
                        .iter()
                        .map(|invoice| {
                            view! {
                                <InvoiceRow
                                    invoice=*invoice
                                    downloads=downloads
                                    pressed=pressed
                                    on_download=on_download
                                />
                            }
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
