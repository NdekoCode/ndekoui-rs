use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, TriangleAlertIcon};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::segments::{Segment, Segments};

use super::data::ORDER;
use super::session::PageVersion;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const NOTE: &str =
    "flex items-start gap-1.5 text-xs leading-5 transition-opacity duration-300 starting:opacity-0";

fn money_of(value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &MONEY);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn versions() -> Vec<Segment> {
    let before = Segment::new("before", "Before");
    let after = Segment::new("after", "After");
    vec![before, after]
}

fn version_value_of(version: PageVersion) -> String {
    let value = match version {
        PageVersion::Before => "before",
        PageVersion::After => "after",
    };
    value.to_string()
}

fn version_of(value: &str) -> PageVersion {
    if value == "after" {
        return PageVersion::After;
    }
    PageVersion::Before
}

fn total_of(version: PageVersion) -> f64 {
    if version == PageVersion::After {
        return ORDER.total_after;
    }
    ORDER.total_before
}

fn hint_of(can_compare: bool) -> &'static str {
    if can_compare {
        return "Checkout, order summary";
    }
    "The page as it is today. The fixed one shows once the tests pass"
}

/// One line of the order: what it is and what it costs.
#[component]
fn SummaryRow(#[props(into)] label: String, #[props(into)] value: String) -> Element {
    rsx! {
        div { class: "flex items-baseline justify-between gap-3",
            dt { class: "text-muted-foreground min-w-0 truncate", "{label}" }
            dd { class: "shrink-0 tabular-nums", "{value}" }
        }
    }
}

/// The checkout page of the invented shop, drawn in HTML: nothing in it can
/// be pressed.
#[component]
fn OrderSummary(version: PageVersion) -> Element {
    let subtotal = money_of(ORDER.subtotal);
    let discount = money_of(ORDER.discount);
    let code_label = format!("Code {}", ORDER.code);
    let discount_value = format!("-{discount}");
    let total = total_of(version);

    rsx! {
        div {
            role: "group",
            "aria-label": "Checkout page, order summary",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex w-full max-w-sm flex-col gap-3 self-center rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            p { class: "text-sm font-medium", "Order summary" }
            dl { class: "flex flex-col gap-2 text-[13px]",
                SummaryRow { label: ORDER.item, value: subtotal }
                SummaryRow { label: code_label, value: discount_value }
                SummaryRow { label: "Shipping", value: "Free" }
            }
            div { class: "bg-foreground/[0.04] flex items-baseline justify-between gap-3 rounded-lg px-3 py-2",
                span { class: "text-[13px] font-medium", "Total" }
                MotionNumber {
                    value: total,
                    format: MONEY,
                    class: "text-2xl leading-8 font-semibold",
                }
            }
            span {
                "aria-hidden": "true",
                class: "bg-primary text-primary-foreground pointer-events-none flex h-8 items-center justify-center rounded-full text-[13px] font-medium select-none",
                "Pay now"
            }
        }
    }
}

/// What the page gets right or wrong. Each version draws a new note, so it
/// fades in again.
#[component]
fn VersionNote(version: PageVersion) -> Element {
    let subtotal = money_of(ORDER.subtotal);
    let discount = money_of(ORDER.discount);
    let right_total = money_of(ORDER.total_after);
    if version == PageVersion::After {
        return rsx! {
            p { class: "text-success-foreground {NOTE}",
                CheckIcon { class: "mt-0.5 size-3.5 shrink-0" }
                "{subtotal} less {discount} is {right_total}, and the page says so"
            }
        };
    }
    let wrong_total = money_of(ORDER.total_before);
    rsx! {
        p { class: "text-warning-foreground {NOTE}",
            TriangleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
            "{subtotal} less {discount} is {right_total}. The page says {wrong_total}"
        }
    }
}

/// The fixed page exists once the tests pass. Until then there is nothing
/// to compare with, so the switch stays away.
#[component]
pub fn PreviewView(
    version: PageVersion,
    can_compare: bool,
    on_version_change: EventHandler<PageVersion>,
) -> Element {
    let value = version_value_of(version);
    let hint = hint_of(can_compare);
    let version_key = version_value_of(version);
    let pick = move |value: String| {
        let picked = version_of(&value);
        on_version_change.call(picked);
    };

    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto",
            div { class: "flex min-h-7 flex-wrap items-center gap-x-3 gap-y-2",
                if can_compare {
                    Segments {
                        label: "Version of the page",
                        value,
                        segments: versions(),
                        on_value_change: pick,
                    }
                }
                p { class: "text-muted-foreground text-xs", "{hint}" }
            }
            OrderSummary { version }
            VersionNote { key: "{version_key}", version }
        }
    }
}
