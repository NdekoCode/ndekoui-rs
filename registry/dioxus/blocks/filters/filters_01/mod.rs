pub mod amount_filter;
pub mod data;
pub mod invoice_model;
pub mod motion_parts;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileTextIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::amount_filter::AmountFilter;
use self::data::{
    AmountRange, INVOICES, Invoice, STATUS_FILTERS, StatusFilter, WORKSPACE, status_details_of,
    status_value_of,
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

/// One invoice of the list, opening into its place and closing when the
/// filters drop it.
#[component]
fn InvoiceRow(invoice: &'static Invoice, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let status = status_details_of(invoice.status);
    let amount = format_amount(invoice.amount);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-14 items-center gap-3 px-4",
                span { class: "keycap-3d text-muted-foreground hidden size-8 shrink-0 items-center justify-center rounded-lg sm:flex",
                    FileTextIcon {}
                }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium", "{invoice.client}" }
                    p { class: "text-muted-foreground truncate text-xs tabular-nums",
                        "{invoice.number} · {invoice.issued_on}"
                    }
                }
                div { class: "flex flex-col items-end gap-1 sm:flex-row-reverse sm:items-center sm:gap-4",
                    span { class: "text-[13px] font-medium tabular-nums sm:w-20 sm:text-right",
                        "{amount}"
                    }
                    Chip { color: status.color, "{status.label}" }
                }
            }
        }
    }
}

/// What the list shows when no invoice passes the filters, with the way
/// back to all of them.
#[component]
fn NoMatch(line: String, on_reset: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col items-center px-6 py-10 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                FileTextIcon {}
            }
            p { class: "mt-4 text-sm font-medium", "Nothing matches these filters" }
            p { class: "text-muted-foreground mt-1 max-w-sm text-[13px] text-balance",
                "{line}"
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| on_reset.call(()),
                class: "mt-4",
                XIcon {}
                "Reset filters"
            }
        }
    }
}

/// A list of invoices narrowed by status tabs and an amount range picked
/// over a histogram of the amounts; the rows open and close as the filters
/// change, and an empty result offers to reset them.
#[component]
pub fn Filters01() -> Element {
    let mut status = use_signal(|| StatusFilter::All);
    let mut range = use_signal(|| FULL_RANGE);
    let should_reduce_motion = use_prefers_reduced_motion();
    let height_presence = height_presence_of(should_reduce_motion());
    let current_status = status();
    let current_range = range();
    let status_invoices = invoices_of_status(current_status);
    let shown = invoices_in_range(&status_invoices, current_range);
    let shown_count = shown.len();
    let shown_value = shown_count as f64;
    let shown_total = total_of(&shown);
    let is_empty = shown_count == 0;
    let count_noun = invoice_count_label(shown_count);
    let status_value = status_value_of(current_status);
    let list = use_presence_list(&shown, invoice_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let no_match = use_presence(is_empty, height_presence);
    // The empty state keeps the line it last showed while it leaves, as
    // React's leaving child keeps its props.
    let mut kept_line = use_hook(|| CopyValue::new(String::new()));
    if is_empty {
        let line = empty_line_of(current_status, current_range);
        kept_line.set(line);
    }
    let line = kept_line.cloned();
    let pick_status = move |value: String| {
        if let Some(filter) = status_filter_of(&value) {
            status.set(filter);
        }
    };
    let reset_filters = move |()| {
        status.set(StatusFilter::All);
        range.set(FULL_RANGE);
    };
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            div { class: "mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-6 md:px-6 md:py-10",
                header { class: "flex flex-wrap items-end justify-between gap-x-4 gap-y-1",
                    div { class: "flex flex-col gap-0.5",
                        h1 { class: "text-lg font-semibold text-balance", "{WORKSPACE.title}" }
                        p { class: "text-muted-foreground text-xs",
                            "{WORKSPACE.period} · Illustrative figures"
                        }
                    }
                    p { class: "text-muted-foreground text-[13px]",
                        MotionNumber {
                            value: shown_value,
                            class: "text-foreground font-medium",
                        }
                        " {count_noun} · "
                        MotionNumber {
                            value: shown_total,
                            locale: CURRENCY_LOCALE,
                            format: CURRENCY_FORMAT,
                            class: "text-foreground font-medium",
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    Tabs { value: "{status_value}", on_value_change: pick_status,
                        TabsList {
                            variant: TabsListVariant::Segmented,
                            aria_label: "Status",
                            for filter in STATUS_FILTERS.iter() {
                                TabsTab {
                                    key: "{filter.label}",
                                    value: status_value_of(filter.id),
                                    "{filter.label}"
                                }
                            }
                        }
                    }
                    AmountFilter {
                        invoices: status_invoices,
                        value: current_range,
                        on_value_change: move |next: AmountRange| range.set(next),
                    }
                }
                section { aria_label: "Matching invoices", class: LIST_SURFACE,
                    ul { class: "max-h-[30rem] overflow-y-auto",
                        for row in rows {
                            InvoiceRow {
                                key: "{row.key}",
                                invoice: row.item,
                                presence: row.presence,
                                motion: height_presence,
                            }
                        }
                    }
                    if no_match.is_mounted() {
                        div {
                            class: "overflow-hidden",
                            style: no_match.style(),
                            "data-ndekoui-presence": no_match.mark(),
                            onmounted: move |event| no_match.on_mounted(event),
                            NoMatch { line, on_reset: reset_filters }
                        }
                    }
                }
            }
        }
    }
}
