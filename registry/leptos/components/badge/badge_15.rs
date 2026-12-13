use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::parts::use_hover::use_hover;
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

/// A billing period the pill can show.
#[derive(Clone, Copy, PartialEq)]
enum Period {
    Monthly,
    Yearly,
}

/// A year costs ten months, so a digit comes and goes with the change and
/// the pill has a width to follow.
fn amount_of(period: Period) -> f64 {
    match period {
        Period::Monthly => 24.0,
        Period::Yearly => 240.0,
    }
}

fn caption_of(period: Period) -> &'static str {
    match period {
        Period::Monthly => "Billed monthly",
        Period::Yearly => "Billed yearly",
    }
}

fn period_of(value: &str) -> Period {
    if value == "yearly" {
        return Period::Yearly;
    }
    Period::Monthly
}

fn value_of(period: Period) -> &'static str {
    match period {
        Period::Monthly => "monthly",
        Period::Yearly => "yearly",
    }
}

fn periods() -> Vec<Segment> {
    vec![
        Segment::new("monthly", "Monthly"),
        Segment::new("yearly", "Yearly"),
    ]
}

/// Whole dollars, as `{ style: 'currency', currency: 'USD',
/// maximumFractionDigits: 0 }` writes them.
const WHOLE_DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

/// Long enough in each period for the figures to land and be read before
/// they roll again.
const MONTHLY_HOLD_MS: f64 = 1800.0;

const YEARLY_HOLD_MS: f64 = 3000.0;

const RESTART_HOLD_MS: f64 = 1500.0;

const PILL: &str = "bg-primary/10 text-primary-ink inline-flex h-11 items-center rounded-full px-5 text-2xl font-semibold";

fn spoken_amount_of(amount: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &WHOLE_DOLLARS);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn announcement_of(period: Period) -> String {
    let amount = spoken_amount_of(amount_of(period));
    let caption = caption_of(period).to_lowercase();
    format!("{amount}, {caption}")
}

/// A pill with a price in it and the period under it: the figures roll to
/// a new amount while the pill eases to their width, and only the words
/// that change in the caption roll.
#[component]
fn PricePill(
    #[prop(into)] amount: Signal<f64>,
    #[prop(into)] caption: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <span class=PILL>
                <AnimatedSize
                    r#as=AnimatedSizeAs::Span
                    axis=SizeAxis::Width
                    content_class="flex items-baseline"
                >
                    <MotionNumber value=amount format=WHOLE_DOLLARS class="leading-8" />
                </AnimatedSize>
            </span>
            <p class="text-muted-foreground flex text-xs">
                <WordRoll text=caption value=amount />
            </p>
        </div>
    }
}

/// A price pill that rolls between the monthly and the yearly price, on
/// its own until a pointer rests on it, or from the period switch.
#[component]
pub fn Badge15() -> impl IntoView {
    let period = RwSignal::new(Period::Monthly);
    let announcement = RwSignal::new(String::new());
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(MONTHLY_HOLD_MS, move || period.set(Period::Yearly)),
        AutoplayStep::new(YEARLY_HOLD_MS, move || period.set(Period::Monthly)),
    ];
    let is_enabled = Signal::derive(move || !is_hovered.get());
    let options = AutoplayOptions::new()
        .loop_after(RESTART_HOLD_MS)
        .on_reset(move || period.set(Period::Monthly))
        .enabled(is_enabled);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let choose = Callback::new(move |value: String| {
        let next = period_of(&value);
        period.set(next);
        announcement.set(announcement_of(next));
    });
    let amount = Signal::derive(move || amount_of(period.get()));
    let caption = Signal::derive(move || caption_of(period.get()).to_string());
    let value = Signal::derive(move || value_of(period.get()).to_string());
    let message = Signal::derive(move || announcement.get());
    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full max-w-[22rem] flex-col items-center gap-5"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <PricePill amount=amount caption=caption />
            <div class="flex flex-col items-center gap-2">
                <Segments
                    value=value
                    segments=periods()
                    on_value_change=choose
                    label="Billing period"
                />
                <p class="text-muted-foreground text-xs">"Illustrative prices"</p>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
