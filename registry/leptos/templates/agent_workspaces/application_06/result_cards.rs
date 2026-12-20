use leptos::prelude::*;
use ndekoui_leptos::icons::{FileSpreadsheetIcon, ShareIcon};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::{FINANCE_TEAM, Invoice, Person, ResultKind, UNPAID, UNPAID_TOTAL};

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

fn invoice_row_of(invoice: &'static Invoice) -> impl IntoView + use<> {
    let late = format!("{}, {} days late", invoice.depot, invoice.days_late);
    view! {
        <li class="flex items-center gap-2.5 py-1.5">
            <Avatar seed=invoice.customer class="size-6" />
            <span class="flex min-w-0 flex-1 flex-col leading-tight">
                <span class="truncate text-[13px]">{invoice.customer}</span>
                <span class="text-muted-foreground truncate text-xs">{late}</span>
            </span>
            <span class="shrink-0 text-[13px] font-medium tabular-nums">
                {usd_of(invoice.amount_usd)}
            </span>
        </li>
    }
}

fn person_row_of(person: &'static Person) -> impl IntoView + use<> {
    view! {
        <li class="flex items-center gap-2.5 py-1.5">
            <Avatar seed=person.name class="size-6" />
            <span class="min-w-0 flex-1 truncate text-[13px]">{person.name}</span>
            <span class="text-muted-foreground shrink-0 text-xs">{person.role}</span>
        </li>
    }
}

/// The unpaid invoices the agent found, the largest first.
#[component]
fn InvoicesCard() -> impl IntoView {
    let hidden = UNPAID_TOTAL.count - UNPAID.len();
    let invoices = UNPAID.iter().map(invoice_row_of);
    let invoices = invoices.collect_view();

    view! {
        <section aria-label="Unpaid invoices" class=CARD>
            <header class="flex items-center gap-2.5 p-3 pb-1.5">
                <span aria-hidden="true" class=KEYCAP>
                    <FileSpreadsheetIcon class="size-3.5" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h3 class="truncate text-sm font-medium">"Unpaid invoices, March"</h3>
                    <span class="text-muted-foreground truncate text-xs">"Kinshasa and Goma"</span>
                </div>
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </header>
            <ul aria-label="Largest unpaid invoices" class="flex flex-col px-3">
                {invoices}
            </ul>
            <p class="bg-foreground/[0.04] mt-1.5 flex items-center justify-between gap-2 px-3 py-2 text-xs">
                <span class="text-muted-foreground">{hidden} " more invoices"</span>
                <span class="tabular-nums">
                    {UNPAID_TOTAL.count} " unpaid, "
                    <span class="font-medium">{usd_of(UNPAID_TOTAL.usd)}</span>
                </span>
            </p>
        </section>
    }
}

/// The shared list and the people who can open it.
#[component]
fn SharedCard() -> impl IntoView {
    let people = FINANCE_TEAM.iter().map(person_row_of);
    let people = people.collect_view();

    view! {
        <section aria-label="Shared list" class=CARD>
            <header class="flex items-center gap-2.5 p-3 pb-1.5">
                <span aria-hidden="true" class=KEYCAP>
                    <ShareIcon class="size-3.5" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h3 class="truncate font-mono text-[13px] font-medium">"unpaid-march.xlsx"</h3>
                    <span class="text-muted-foreground truncate text-xs">
                        "Shared with the finance team"
                    </span>
                </div>
                <Badge variant=BadgeVariant::Success>"Can comment"</Badge>
            </header>
            <ul aria-label="People with access" class="flex flex-col px-3 pb-2">
                {people}
            </ul>
        </section>
    }
}

/// What a step produced, as a card under it.
#[component]
pub fn ResultCard(kind: ResultKind) -> impl IntoView {
    if kind == ResultKind::Invoices {
        return view! { <InvoicesCard /> }.into_any();
    }
    view! { <SharedCard /> }.into_any()
}
