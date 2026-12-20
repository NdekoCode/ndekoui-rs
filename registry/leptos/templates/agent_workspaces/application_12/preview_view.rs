use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, TriangleAlertIcon};
use ndekoui_leptos::number_format::{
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
fn SummaryRow(label: String, value: String) -> impl IntoView {
    view! {
        <div class="flex items-baseline justify-between gap-3">
            <dt class="text-muted-foreground min-w-0 truncate">{label}</dt>
            <dd class="shrink-0 tabular-nums">{value}</dd>
        </div>
    }
}

/// The checkout page of the invented shop, drawn in HTML: nothing in it can
/// be pressed.
#[component]
fn OrderSummary(version: Signal<PageVersion>) -> impl IntoView {
    let subtotal = money_of(ORDER.subtotal);
    let discount = money_of(ORDER.discount);
    let code_label = format!("Code {}", ORDER.code);
    let discount_value = format!("-{discount}");
    let total = Signal::derive(move || total_of(version.get()));

    view! {
        <div
            role="group"
            aria-label="Checkout page, order summary"
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex w-full max-w-sm flex-col gap-3 self-center rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <p class="text-sm font-medium">"Order summary"</p>
            <dl class="flex flex-col gap-2 text-[13px]">
                <SummaryRow label=ORDER.item.to_string() value=subtotal />
                <SummaryRow label=code_label value=discount_value />
                <SummaryRow label="Shipping".to_string() value="Free".to_string() />
            </dl>
            <div class="bg-foreground/[0.04] flex items-baseline justify-between gap-3 rounded-lg px-3 py-2">
                <span class="text-[13px] font-medium">"Total"</span>
                <MotionNumber value=total format=MONEY class="text-2xl leading-8 font-semibold" />
            </div>
            <span
                aria-hidden="true"
                class="bg-primary text-primary-foreground pointer-events-none flex h-8 items-center justify-center rounded-full text-[13px] font-medium select-none"
            >
                "Pay now"
            </span>
        </div>
    }
}

/// What the page gets right or wrong. Each version draws a new note, so it
/// fades in again.
fn version_note(version: PageVersion) -> AnyView {
    let subtotal = money_of(ORDER.subtotal);
    let discount = money_of(ORDER.discount);
    let right_total = money_of(ORDER.total_after);
    if version == PageVersion::After {
        return view! {
            <p class=format!("text-success-foreground {NOTE}")>
                <CheckIcon class="mt-0.5 size-3.5 shrink-0" />
                {subtotal} " less " {discount} " is " {right_total} ", and the page says so"
            </p>
        }
        .into_any();
    }
    let wrong_total = money_of(ORDER.total_before);
    view! {
        <p class=format!("text-warning-foreground {NOTE}")>
            <TriangleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
            {subtotal} " less " {discount} " is " {right_total} ". The page says " {wrong_total}
        </p>
    }
    .into_any()
}

/// The fixed page exists once the tests pass. Until then there is nothing
/// to compare with, so the switch stays away.
#[component]
pub fn PreviewView(
    #[prop(into)] version: Signal<PageVersion>,
    #[prop(into)] can_compare: Signal<bool>,
    on_version_change: Callback<PageVersion>,
) -> impl IntoView {
    let value = Signal::derive(move || version_value_of(version.get()));
    let pick = Callback::new(move |value: String| {
        let picked = version_of(&value);
        on_version_change.run(picked);
    });

    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">
            <div class="flex min-h-7 flex-wrap items-center gap-x-3 gap-y-2">
                <Show when=move || can_compare.get()>
                    <Segments
                        label="Version of the page"
                        value=value
                        segments=versions()
                        on_value_change=pick
                    />
                </Show>
                <p class="text-muted-foreground text-xs">{move || hint_of(can_compare.get())}</p>
            </div>
            <OrderSummary version=version />
            {move || version_note(version.get())}
        </div>
    }
}
