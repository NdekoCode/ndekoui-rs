use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileSpreadsheetIcon, ShareIcon};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::{FINANCE_TEAM, ResultKind, UNPAID, UNPAID_TOTAL};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] mt-2 overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[opacity,scale] duration-300 ease-(--ease-out-strong) starting:scale-[1.02] starting:opacity-0";

const KEYCAP: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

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

/// The unpaid invoices the agent found, the largest first.
#[component]
fn InvoicesCard() -> Element {
    let hidden = UNPAID_TOTAL.count - UNPAID.len();
    let total = usd_of(UNPAID_TOTAL.usd);

    rsx! {
        section { "aria-label": "Unpaid invoices", class: CARD,
            header { class: "flex items-center gap-2.5 p-3 pb-1.5",
                span { "aria-hidden": "true", class: KEYCAP,
                    FileSpreadsheetIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h3 { class: "truncate text-sm font-medium", "Unpaid invoices, March" }
                    span { class: "text-muted-foreground truncate text-xs", "Kinshasa and Goma" }
                }
                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
            }
            ul {
                "aria-label": "Largest unpaid invoices",
                class: "flex flex-col px-3",
                for invoice in UNPAID {
                    li {
                        key: "{invoice.customer}",
                        class: "flex items-center gap-2.5 py-1.5",
                        Avatar { seed: invoice.customer, class: "size-6" }
                        span { class: "flex min-w-0 flex-1 flex-col leading-tight",
                            span { class: "truncate text-[13px]", "{invoice.customer}" }
                            span { class: "text-muted-foreground truncate text-xs",
                                "{invoice.depot}, {invoice.days_late} days late"
                            }
                        }
                        span { class: "shrink-0 text-[13px] font-medium tabular-nums",
                            "{usd_of(invoice.amount_usd)}"
                        }
                    }
                }
            }
            p { class: "bg-foreground/[0.04] mt-1.5 flex items-center justify-between gap-2 px-3 py-2 text-xs",
                span { class: "text-muted-foreground", "{hidden} more invoices" }
                span { class: "tabular-nums",
                    "{UNPAID_TOTAL.count} unpaid, "
                    span { class: "font-medium", "{total}" }
                }
            }
        }
    }
}

/// The shared list and the people who can open it.
#[component]
fn SharedCard() -> Element {
    rsx! {
        section { "aria-label": "Shared list", class: CARD,
            header { class: "flex items-center gap-2.5 p-3 pb-1.5",
                span { "aria-hidden": "true", class: KEYCAP,
                    ShareIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h3 { class: "truncate font-mono text-[13px] font-medium", "unpaid-march.xlsx" }
                    span { class: "text-muted-foreground truncate text-xs",
                        "Shared with the finance team"
                    }
                }
                Badge { variant: BadgeVariant::Success, "Can comment" }
            }
            ul {
                "aria-label": "People with access",
                class: "flex flex-col px-3 pb-2",
                for person in FINANCE_TEAM {
                    li {
                        key: "{person.name}",
                        class: "flex items-center gap-2.5 py-1.5",
                        Avatar { seed: person.name, class: "size-6" }
                        span { class: "min-w-0 flex-1 truncate text-[13px]", "{person.name}" }
                        span { class: "text-muted-foreground shrink-0 text-xs", "{person.role}" }
                    }
                }
            }
        }
    }
}

/// What a step produced, as a card under it.
#[component]
pub fn ResultCard(kind: ResultKind) -> Element {
    if kind == ResultKind::Invoices {
        return rsx! {
            InvoicesCard {}
        };
    }
    rsx! {
        SharedCard {}
    }
}
