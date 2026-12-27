pub mod invoices;
pub mod model;
pub mod order;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;

use crate::components::ui::live_region::LiveRegion;

use self::invoices::{FailedNotice, InvoiceRow};
use self::model::Billing;
use self::order::{OrderForm, Summary};

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PAY_MS: u64 = 1_100;

#[component]
pub fn Settings12() -> impl IntoView {
    let billing = RwSignal::new(Billing::new());
    let is_paying = Memo::new(move |_| billing.with(|billing| billing.is_paying));
    let is_retrying = Memo::new(move |_| billing.with(Billing::is_retrying));
    Effect::new(move |_| {
        if !is_paying.get() {
            return;
        }
        let timer = start_timeout(move || billing.update(Billing::settle), PAY_MS);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        if !is_retrying.get() {
            return;
        }
        let timer = start_timeout(move || billing.update(Billing::finish_retry), PAY_MS);
        on_cleanup(move || timer.clear());
    });
    let failed = Memo::new(move |_| billing.with(Billing::failed));
    let invoices = Memo::new(move |_| billing.with(|billing| billing.invoices.clone()));
    let message = Signal::derive(move || billing.with(|billing| billing.spoken.clone()));
    let notice = move || {
        let invoice = failed.get();
        invoice.map(|invoice| view! { <FailedNotice invoice=invoice billing=billing /> })
    };
    let rows = move || {
        let invoices = invoices.get().into_iter();
        invoices
            .map(|invoice| view! { <InvoiceRow invoice=invoice /> })
            .collect_view()
    };
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full px-4 py-8">
            <div class="mx-auto flex max-w-4xl flex-col gap-5">
                <header class="flex flex-wrap items-end justify-between gap-2">
                    <div>
                        <h1 class="text-xl font-semibold">"Billing"</h1>
                        <p class="text-muted-foreground text-[13px]">
                            "What Loom House pays, and what a change would cost."
                        </p>
                    </div>
                    <p class="text-muted-foreground text-xs">"Illustrative prices"</p>
                </header>
                {notice}
                <section
                    aria-label="Plan and seats"
                    class=cn(
                        &[CARD, "grid items-start gap-6 @3xl:grid-cols-[minmax(0,1fr)_18rem]"],
                    )
                >
                    <OrderForm billing=billing />
                    <Summary billing=billing />
                </section>
                <section class=CARD>
                    <h2 class="text-sm font-medium">"Invoices"</h2>
                    <ul class="mt-1 flex flex-col">{rows}</ul>
                </section>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
