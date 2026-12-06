use std::borrow::Cow;

use leptos::prelude::*;
use ndekoui_leptos::icons::{BriefcaseIcon, CheckIcon, ClockIcon, DownloadIcon};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::button::ButtonVariant;
use crate::components::ui::chip::Chip;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::modal_frame::{
    ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::swap::Swap;

struct TimeEntry {
    id: &'static str,
    task: &'static str,
    date: &'static str,
    minutes: u32,
}

const ENTRIES: [TimeEntry; 3] = [
    TimeEntry {
        id: "entry-1",
        task: "Design system audit",
        date: "Mon 5 Oct",
        minutes: 270,
    },
    TimeEntry {
        id: "entry-2",
        task: "Onboarding screens",
        date: "Wed 7 Oct",
        minutes: 90,
    },
    TimeEntry {
        id: "entry-3",
        task: "Review with the client",
        date: "Fri 9 Oct",
        minutes: 120,
    },
];

const HOURLY_RATE: f64 = 62.0;

const FEE_PERCENT: f64 = 10.0;

const MINUTES_PER_HOUR: u32 = 60;

const CLIENT_GEM: &str = "--gem:var(--info)";

const EXPORT_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Export invoice"),
    working: Cow::Borrowed("Exporting"),
    done: Cow::Borrowed("Exported"),
};

/// An amount in dollars, as `Intl.NumberFormat('en-US', { style:
/// 'currency', currency: 'USD' })` writes it.
fn money(value: f64) -> String {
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

fn duration_of(minutes: u32) -> String {
    let hours = minutes / MINUTES_PER_HOUR;
    let rest = minutes % MINUTES_PER_HOUR;
    format!("{hours}h {rest:02}m")
}

fn total_minutes_of(entries: &[TimeEntry]) -> u32 {
    let mut total = 0;
    for entry in entries {
        total += entry.minutes;
    }
    total
}

fn payment_labels_of(is_paid: bool) -> ActionLabels {
    if is_paid {
        return ActionLabels {
            idle: Cow::Borrowed("Mark as unpaid"),
            working: Cow::Borrowed("Saving"),
            done: Cow::Borrowed("Saved"),
        };
    }
    ActionLabels {
        idle: Cow::Borrowed("Mark as paid"),
        working: Cow::Borrowed("Saving"),
        done: Cow::Borrowed("Saved"),
    }
}

#[component]
fn StatusChip(is_paid: RwSignal<bool>) -> impl IntoView {
    let status_key = Signal::derive(move || is_paid.get().to_string());
    view! {
        <Swap swap_key=status_key>
            <Show when=move || is_paid.get()>
                <Chip color="var(--success)">
                    <CheckIcon stroke_width=2.5 />
                    "Paid"
                </Chip>
            </Show>
            <Show when=move || !is_paid.get()>
                <Chip color="var(--warning)">
                    <ClockIcon stroke_width=2.25 />
                    "Pending"
                </Chip>
            </Show>
        </Swap>
    }
}

fn entry_row_of(entry: &'static TimeEntry) -> impl IntoView + use<> {
    let duration = duration_of(entry.minutes);
    view! {
        <tr class="hairline-b border-border">
            <td class="w-full max-w-0 truncate px-3 py-2.5">{entry.task}</td>
            <td class="text-muted-foreground px-3 py-2.5 whitespace-nowrap">{entry.date}</td>
            <td class="px-3 py-2.5 text-right whitespace-nowrap tabular-nums">{duration}</td>
        </tr>
    }
}

#[component]
fn EntriesTable(total_minutes: u32) -> impl IntoView {
    let total = duration_of(total_minutes);
    view! {
        <div class="bg-foreground/[0.04] overflow-hidden rounded-xl">
            <table class="w-full text-[13px]">
                <caption class="sr-only">"Time entries of the invoice"</caption>
                <thead>
                    <tr class="hairline-b border-border text-muted-foreground text-xs">
                        <th scope="col" class="px-3 py-2 text-left font-medium">
                            "Task"
                        </th>
                        <th scope="col" class="px-3 py-2 text-left font-medium">
                            "Date"
                        </th>
                        <th scope="col" class="px-3 py-2 text-right font-medium">
                            "Time"
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <For each=move || ENTRIES.iter() key=|entry| entry.id let:entry>
                        {entry_row_of(entry)}
                    </For>
                </tbody>
                <tfoot>
                    <tr>
                        <th scope="row" colspan="2" class="px-3 py-2.5 text-left font-medium">
                            "Total"
                        </th>
                        <td class="px-3 py-2.5 text-right font-medium whitespace-nowrap tabular-nums">
                            {total}
                        </td>
                    </tr>
                </tfoot>
            </table>
        </div>
    }
}

#[component]
fn PaymentRecordContent() -> impl IntoView {
    let is_paid = RwSignal::new(false);
    let payment = use_timed_action();
    let exporting = use_timed_action();
    let total_minutes = total_minutes_of(&ENTRIES);
    let hours = f64::from(total_minutes) / f64::from(MINUTES_PER_HOUR);
    let earned = hours * HOURLY_RATE;
    let fee = earned * FEE_PERCENT / 100.0;
    let take_home = earned - fee;
    let payment_labels = Signal::derive(move || payment_labels_of(is_paid.get()));
    let toggle_paid = move |_| {
        let flip = move || is_paid.update(|paid| *paid = !*paid);
        payment.run(flip);
    };
    let export_invoice = move |_| exporting.run(|| {});
    let rate = money(HOURLY_RATE);
    let rate_chip = format!("Hourly · {rate}");
    let worked = format!("{hours} h × {rate}");
    let fee_label = format!("Platform fee, {FEE_PERCENT}%");
    let fee_amount = money(fee);
    let fee_text = format!("−{fee_amount}");
    view! {
        <ModalHeader>
            <ModalTitle>"Payment record"</ModalTitle>
            <ModalDescription>"Invoice INV-2026-118 · October 2026"</ModalDescription>
        </ModalHeader>
        <dl class="grid grid-cols-2 gap-4">
            <div class="flex min-w-0 flex-col gap-1">
                <dt class="text-muted-foreground text-xs">"Client"</dt>
                <dd class="flex min-w-0 items-center gap-2 text-[13px] font-medium">
                    <span
                        style=CLIENT_GEM
                        class="gem-plate flex size-5 shrink-0 items-center justify-center rounded-[5px]"
                    >
                        <BriefcaseIcon class="size-3" stroke_width=2.25 />
                    </span>
                    <span class="truncate">"Fernwick Studio"</span>
                </dd>
            </div>
            <div class="flex min-w-0 flex-col gap-1">
                <dt class="text-muted-foreground text-xs">"Job"</dt>
                <dd class="truncate text-[13px] font-medium">"Product design"</dd>
            </div>
        </dl>
        <div class="flex flex-wrap items-center gap-1.5">
            <StatusChip is_paid=is_paid />
            <Chip color="var(--info)">{rate_chip}</Chip>
        </div>
        <EntriesTable total_minutes=total_minutes />
        <dl class="flex flex-col gap-2 text-[13px]">
            <div class="flex items-baseline justify-between gap-4">
                <dt class="text-muted-foreground">{worked}</dt>
                <dd class="tabular-nums">{money(earned)}</dd>
            </div>
            <div class="flex items-baseline justify-between gap-4">
                <dt class="text-muted-foreground">{fee_label}</dt>
                <dd class="tabular-nums">{fee_text}</dd>
            </div>
            <div class="flex items-end justify-between gap-4 pt-2">
                <dt class="flex flex-col gap-0.5">
                    <span class="font-medium">"Take-home"</span>
                    <span class="text-muted-foreground text-xs">"Illustrative figures"</span>
                </dt>
                <dd class="text-2xl font-semibold tabular-nums">{money(take_home)}</dd>
            </div>
        </dl>
        <ModalFooter>
            <ActionButton
                variant=ButtonVariant::Outline
                state=payment.state()
                labels=payment_labels
                on_click=toggle_paid
            />
            <ActionButton
                state=exporting.state()
                labels=EXPORT_LABELS
                idle_icon=|| view! { <DownloadIcon /> }
                on_click=export_invoice
            />
        </ModalFooter>
    }
}

/// A payment record: the client, the time entries and the take-home, with
/// actions that mark it paid and export the invoice.
#[component]
pub fn Modal14() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open payment record" size=ModalSize::Md>
            <PaymentRecordContent />
        </ModalPreview>
    }
}
