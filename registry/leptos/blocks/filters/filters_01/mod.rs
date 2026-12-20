pub mod amount_filter;
pub mod data;
pub mod invoice_model;
pub mod motion_parts;

use leptos::prelude::*;
use ndekoui_leptos::icons::{FileTextIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::amount_filter::AmountFilter;
use self::data::{
    AmountRange, INVOICES, Invoice, STATUS_FILTERS, StatusFilter, StatusOption, WORKSPACE,
    status_details_of, status_value_of,
};
use self::invoice_model::{
    CURRENCY_FORMAT, CURRENCY_LOCALE, FULL_RANGE, empty_line_of, format_amount,
    invoice_count_label, invoices_in_range, matches_status, total_of,
};
use self::motion_parts::height_presence_of;

const LIST_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

fn status_filter_of(value: &str) -> Option<StatusFilter> {
    let found = STATUS_FILTERS
        .iter()
        .find(|filter| status_value_of(filter.id) == value);
    let filter = found?;
    Some(filter.id)
}

fn invoices_of_status(status: StatusFilter) -> Vec<&'static Invoice> {
    let kept = INVOICES
        .iter()
        .filter(|invoice| matches_status(invoice, status));
    kept.collect()
}

fn invoice_key_of(invoice: &&'static Invoice) -> &'static str {
    invoice.id
}

/// The empty state keeps the line it last showed while it leaves, as
/// React's leaving child keeps its props.
fn kept_line_of(current: String, is_shown: bool, last: Option<&String>) -> String {
    if is_shown {
        return current;
    }
    let Some(last) = last else {
        return current;
    };
    last.clone()
}

fn status_tab_of(filter: &'static StatusOption) -> impl IntoView + use<> {
    let value = status_value_of(filter.id);
    let text = filter.label;
    view! { <TabsTab value=value>{text}</TabsTab> }
}

/// One invoice of the list, opening into its place and closing when the
/// filters drop it.
#[component]
fn InvoiceRow(
    invoice: &'static Invoice,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let status = status_details_of(invoice.status);
    let reference = format!("{} · {}", invoice.number, invoice.issued_on);
    let amount = format_amount(invoice.amount);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-14 items-center gap-3 px-4">
                <span class="keycap-3d text-muted-foreground hidden size-8 shrink-0 items-center justify-center rounded-lg sm:flex">
                    <FileTextIcon />
                </span>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{invoice.client}</p>
                    <p class="text-muted-foreground truncate text-xs tabular-nums">{reference}</p>
                </div>
                <div class="flex flex-col items-end gap-1 sm:flex-row-reverse sm:items-center sm:gap-4">
                    <span class="text-[13px] font-medium tabular-nums sm:w-20 sm:text-right">
                        {amount}
                    </span>
                    <Chip color=status.color>{status.label}</Chip>
                </div>
            </div>
        </li>
    }
}

/// What the list shows when no invoice passes the filters, with the way
/// back to all of them.
#[component]
fn NoMatch(
    #[prop(into)] line: Signal<String>,
    #[prop(into)] on_reset: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center px-6 py-10 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <FileTextIcon />
            </span>
            <p class="mt-4 text-sm font-medium">"Nothing matches these filters"</p>
            <p class="text-muted-foreground mt-1 max-w-sm text-[13px] text-balance">
                {move || line.get()}
            </p>
            <Button variant=ButtonVariant::Outline on_click=move |_| on_reset.run(()) class="mt-4">
                <XIcon />
                "Reset filters"
            </Button>
        </div>
    }
}

/// A list of invoices narrowed by status tabs and an amount range picked
/// over a histogram of the amounts; the rows open and close as the filters
/// change, and an empty result offers to reset them.
#[component]
pub fn Filters01() -> impl IntoView {
    let status = RwSignal::new(StatusFilter::All);
    let range = RwSignal::new(FULL_RANGE);
    let should_reduce_motion = use_prefers_reduced_motion();
    let height_presence = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let status_invoices = Memo::new(move |_| {
        let current = status.get();
        invoices_of_status(current)
    });
    let shown = Memo::new(move |_| {
        let current = range.get();
        status_invoices.with(|invoices| invoices_in_range(invoices, current))
    });
    let shown_count = Signal::derive(move || shown.with(Vec::len));
    let shown_value = Signal::derive(move || shown_count.get() as f64);
    let shown_total = Signal::derive(move || shown.with(|shown| total_of(shown)));
    let is_empty = Signal::derive(move || shown_count.get() == 0);
    let empty_line = Memo::new(move |last: Option<&String>| {
        let current_status = status.get();
        let current_range = range.get();
        let current = empty_line_of(current_status, current_range);
        let is_shown = is_empty.get();
        kept_line_of(current, is_shown, last)
    });
    let count_noun = move || invoice_count_label(shown_count.get());
    let status_value = Signal::derive(move || {
        let current = status.get();
        status_value_of(current).to_string()
    });
    let pick_status = move |value: String| {
        if let Some(filter) = status_filter_of(&value) {
            status.set(filter);
        }
    };
    let change_range = Callback::new(move |next: AmountRange| range.set(next));
    let reset_filters = Callback::new(move |()| {
        status.set(StatusFilter::All);
        range.set(FULL_RANGE);
    });
    let rows = use_presence_list(shown, invoice_key_of, PresenceMode::Sync);
    let no_match = use_presence(is_empty, height_presence);
    let tabs = move || {
        let tabs = STATUS_FILTERS.iter().map(status_tab_of);
        tabs.collect_view()
    };
    let period_line = format!("{} · Illustrative figures", WORKSPACE.period);
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <div class="mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-6 md:px-6 md:py-10">
                <header class="flex flex-wrap items-end justify-between gap-x-4 gap-y-1">
                    <div class="flex flex-col gap-0.5">
                        <h1 class="text-lg font-semibold text-balance">{WORKSPACE.title}</h1>
                        <p class="text-muted-foreground text-xs">{period_line}</p>
                    </div>
                    <p class="text-muted-foreground text-[13px]">
                        <MotionNumber value=shown_value class="text-foreground font-medium" />
                        " "
                        {count_noun}
                        " · "
                        <MotionNumber
                            value=shown_total
                            locale=CURRENCY_LOCALE
                            format=CURRENCY_FORMAT
                            class="text-foreground font-medium"
                        />
                    </p>
                </header>
                <div class="flex flex-wrap items-center gap-2">
                    <Tabs value=status_value on_value_change=pick_status>
                        <TabsList variant=TabsListVariant::Segmented attr:aria-label="Status">
                            {tabs}
                        </TabsList>
                    </Tabs>
                    <AmountFilter
                        invoices=status_invoices
                        value=range
                        on_value_change=change_range
                    />
                </div>
                <section aria-label="Matching invoices" class=LIST_SURFACE>
                    <ul class="max-h-[30rem] overflow-y-auto">
                        <For each=move || rows.rows() key=|row| row.key let:row>
                            <InvoiceRow
                                invoice=row.item
                                presence=row.presence
                                motion=height_presence
                            />
                        </For>
                    </ul>
                    <Show when=move || no_match.is_mounted()>
                        <div
                            class="overflow-hidden"
                            style=move || no_match.style()
                            node_ref=no_match.node()
                        >
                            <NoMatch line=empty_line on_reset=reset_filters />
                        </div>
                    </Show>
                </section>
            </div>
        </div>
    }
}
