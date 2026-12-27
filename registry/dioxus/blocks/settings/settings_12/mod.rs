pub mod invoices;
pub mod model;
pub mod order;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::ui::live_region::LiveRegion;

use self::invoices::{FailedNotice, InvoiceRow};
use self::model::Billing;
use self::order::{OrderForm, Summary};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PAY_MS: u64 = 1_100;

#[component]
pub fn Settings12() -> Element {
    let mut billing = use_signal(Billing::new);
    let is_paying = use_memo(move || billing.read().is_paying);
    let is_retrying = use_memo(move || billing.read().is_retrying());
    use_cleanup_effect(move || {
        if !is_paying() {
            return;
        }
        let timer = start_timeout(move || billing.write().settle(), PAY_MS);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        if !is_retrying() {
            return;
        }
        let timer = start_timeout(move || billing.write().finish_retry(), PAY_MS);
        on_cleanup(move || timer.clear());
    });
    let failed = billing.read().failed();
    let invoices = billing.read().invoices.clone();
    let message = billing.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full px-4 py-8",
            div { class: "mx-auto flex max-w-4xl flex-col gap-5",
                header { class: "flex flex-wrap items-end justify-between gap-2",
                    div {
                        h1 { class: "text-xl font-semibold", "Billing" }
                        p { class: "text-muted-foreground text-[13px]", "What Loom House pays, and what a change would cost." }
                    }
                    p { class: "text-muted-foreground text-xs", "Illustrative prices" }
                }
                if let Some(invoice) = failed {
                    FailedNotice { invoice, billing }
                }
                section { "aria-label": "Plan and seats", class: cn(&[CARD, "grid items-start gap-6 @3xl:grid-cols-[minmax(0,1fr)_18rem]"]),
                    OrderForm { billing }
                    Summary { billing }
                }
                section { class: CARD,
                    h2 { class: "text-sm font-medium", "Invoices" }
                    ul { class: "mt-1 flex flex-col",
                        for invoice in invoices {
                            InvoiceRow { key: "{invoice.number}-{invoice.cents}", invoice }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
