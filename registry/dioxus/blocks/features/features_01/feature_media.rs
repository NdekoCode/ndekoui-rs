use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::IconProps;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::data::{INVOICE, InvoiceLine, MediaId, PAYMENTS, REMINDERS};

const SURFACE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]";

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

fn media_by_id_entry_of(media_by_id_entry: MediaId) -> Element {
    match media_by_id_entry {
        MediaId::Invoice => rsx! {
            InvoiceMedia {}
        },
        MediaId::Reminders => rsx! {
            RemindersMedia {}
        },
        MediaId::Payments => rsx! {
            PaymentsMedia {}
        },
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

#[component]
fn InvoiceMedia() -> Element {
    let total = invoice_total_of(INVOICE.lines);
    let class = cn(&[SURFACE, "flex w-full max-w-sm flex-col gap-4 p-5"]);
    let text = amount_of(total);
    rsx! {
        div { class,
            div { class: "flex items-start justify-between gap-3",
                div { class: "flex flex-col gap-0.5",
                    p { class: "text-sm font-medium", "{INVOICE.client}" }
                    p { class: "text-muted-foreground text-xs tabular-nums",
                        "{INVOICE.number}, {INVOICE.period}"
                    }
                }
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "text-muted-foreground",
                    "{INVOICE.status}"
                }
            }
            table { class: "w-full text-[13px]",
                caption { class: "sr-only", "Invoice lines" }
                thead {
                    tr { class: "text-muted-foreground hairline-b border-border text-xs",
                        th {
                            "scope": "col",
                            class: "pb-2 text-left font-medium",
                            "Task"
                        }
                        th {
                            "scope": "col",
                            class: "pb-2 text-right font-medium",
                            "Amount"
                        }
                    }
                }
                tbody {
                    {
                        INVOICE
                            .lines
                            .iter()
                            .map(|line| {
                                let line_total = line_total_of(line);
                                rsx! {
                                    tr {
                                        key: "{line.description}",
                                        class: "hairline-b border-border last:border-b-0",
                                        td { class: "py-2",
                                            span { class: "block", "{line.description}" }
                                            span { class: "text-muted-foreground text-xs tabular-nums",
                                                {hours_label_of(line.hours)}
                                                " at "
                                                {amount_of(line.rate)}
                                            }
                                        }
                                        td { class: "py-2 text-right align-top tabular-nums", {amount_of(line_total)} }
                                    }
                                }
                            })
                    }
                }
                tfoot {
                    tr { class: "hairline-t border-border",
                        th {
                            "scope": "row",
                            class: "pt-3 text-left font-medium",
                            "Total"
                        }
                        td { class: "pt-3 text-right font-semibold tabular-nums", {text} }
                    }
                }
            }
        }
    }
}

#[component]
fn RemindersMedia() -> Element {
    let class = cn(&[SURFACE, "flex w-full max-w-sm flex-col gap-1 p-2"]);
    rsx! {
        ol { class,
            for reminder in REMINDERS.iter() {
                li {
                    key: "{reminder.title}",
                    class: "flex items-center gap-3 p-2.5",
                    span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                        {(reminder.icon)(IconProps::default())}
                    }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        p { class: "truncate text-[13px] font-medium", "{reminder.title}" }
                        p { class: "text-muted-foreground text-xs", "{reminder.date}" }
                    }
                    Chip { color: "{reminder.color}", "{reminder.status}" }
                }
            }
        }
    }
}

#[component]
fn PaymentsMedia() -> Element {
    let latest = &PAYMENTS[0];
    let class = cn(&[SURFACE, "flex flex-col gap-1 p-2"]);
    let text = amount_of(latest.amount);
    rsx! {
        div { class: "relative w-full max-w-sm pt-10 sm:pt-0",
            ul { class,
                for payment in PAYMENTS.iter() {
                    li {
                        key: "{payment.invoice}",
                        class: "flex items-center justify-between gap-3 p-2.5",
                        div { class: "flex min-w-0 flex-col",
                            p { class: "truncate text-[13px] font-medium", "{payment.client}" }
                            p { class: "text-muted-foreground text-xs tabular-nums",
                                "{payment.invoice}"
                            }
                        }
                        div { class: "flex shrink-0 flex-col items-end gap-1",
                            span { class: "text-[13px] tabular-nums", {amount_of(payment.amount)} }
                            Chip { color: "{payment.color}", "{payment.status}" }
                        }
                    }
                }
            }
            div { class: "surface-raised absolute -top-2 right-0 flex items-center gap-2.5 rounded-xl py-2 ps-2 pe-3.5 sm:-top-6 sm:-right-4",
                StatusOrb {
                    tone: StatusOrbTone::Success,
                    size: StatusOrbSize::Sm,
                    class: "[&>span]:animate-none",
                }
                p { class: "text-[13px] font-medium tabular-nums",
                    {text}
                    " received"
                }
            }
        }
    }
}

#[component]
pub fn FeatureMedia(id: MediaId) -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            class: "bg-foreground/[0.025] flex min-h-72 items-center justify-center rounded-2xl p-4 sm:p-10",
            {media_by_id_entry_of(id)}
        }
    }
}
