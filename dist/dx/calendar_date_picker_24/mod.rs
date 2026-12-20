use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    DayButtonContent, DayPickerMode, DayPickerPart, DaySelection, Matcher,
};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const GOOD_PRICE_THRESHOLD: i64 = 100;

const PRICED_DAYS: i64 = 180;

const LOWEST_PRICE: i64 = 80;

const PRICE_SPREAD: f64 = 121.0;

const WAVE_STEP: f64 = 12.9898;

const WAVE_SCALE: f64 = 43758.5453;

const MONTHS: &str = "flex-row flex-wrap justify-center gap-x-8 gap-y-4";

const MONTH: &str = concat!(
    "relative before:absolute before:bg-border first-of-type:before:hidden ",
    "max-md:before:inset-x-2 max-md:before:-top-4 max-md:before:h-(--hairline) ",
    "md:before:inset-y-2 md:before:-left-4 md:before:w-(--hairline)",
);

const WEEKDAY: &str = "w-10 sm:w-12";

const DAY_BUTTON: &str = "size-10 sm:size-12";

const TODAY: &str = "*:after:hidden";

const PRICED_DAY: &str = "flex flex-col";

const PRICE: &str = "text-muted-foreground group-data-selected:text-primary-foreground/70 text-[10px] font-medium tabular-nums";

const GOOD_PRICE: &str = "text-success-foreground group-data-selected:text-primary-foreground";

/// The first day with a price: the prices run for 180 days from it.
#[derive(Clone, Copy)]
struct PricesFrom(CalendarDate);

fn pricing_class_names() -> Vec<(DayPickerPart, String)> {
    vec![
        (DayPickerPart::Months, MONTHS.to_string()),
        (DayPickerPart::Month, MONTH.to_string()),
        (DayPickerPart::Weekday, WEEKDAY.to_string()),
        (DayPickerPart::DayButton, DAY_BUTTON.to_string()),
        (DayPickerPart::Today, TODAY.to_string()),
    ]
}

/// A price from 80 to 200 that looks random but is the same for a day on
/// every render.
fn price_of_day(day_index: i64) -> i64 {
    let index = day_index as f64;
    let angle = index * WAVE_STEP;
    let sine = angle.sin();
    let wave = sine * WAVE_SCALE;
    let whole_wave = wave.floor();
    let fraction = wave - whole_wave;
    let spread = fraction * PRICE_SPREAD;
    let offset = spread.floor();
    let whole_offset = offset as i64;
    LOWEST_PRICE + whole_offset
}

/// The day's price, none outside the 180 priced days.
fn price_on(date: CalendarDate, prices: Option<PricesFrom>) -> Option<i64> {
    let PricesFrom(first_day) = prices?;
    let day_index = date.days_since(first_day);
    let is_priced = (0..PRICED_DAYS).contains(&day_index);
    if !is_priced {
        return None;
    }
    Some(price_of_day(day_index))
}

/// The days without a price: before the first priced day and after the
/// last.
fn unpriced_days(first_day: CalendarDate) -> Vec<Matcher> {
    let last_index = PRICED_DAYS - 1;
    let last_day = first_day.add_days(last_index);
    vec![Matcher::Before(first_day), Matcher::After(last_day)]
}

fn good_price_tone_of(is_good_price: bool) -> &'static str {
    if is_good_price {
        return GOOD_PRICE;
    }
    ""
}

/// The price under a day's number, green under 100.
fn price_tag_of(price: i64) -> Element {
    let is_good_price = price < GOOD_PRICE_THRESHOLD;
    let tone = good_price_tone_of(is_good_price);
    let class = cn(&[PRICE, tone]);
    let text = format!("${price}");

    rsx! {
        span { class, "{text}" }
    }
}

/// A day's button content: its number over its price. It runs while the
/// day's button draws, so it reads the prices without a hook.
fn priced_day(date: CalendarDate) -> Element {
    let prices = try_consume_context::<PricesFrom>();
    let price = price_on(date, prices);
    let price_tag = price.map(price_tag_of);
    let day = date.day();

    rsx! {
        span { class: PRICED_DAY,
            "{day}"
            {price_tag}
        }
    }
}

/// Two months to pick one day of the next 180, each day showing its price.
#[component]
pub fn CalendarDatePicker24() -> Element {
    let today = use_hook(clock_today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));
    use_context_provider(|| PricesFrom(today));

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Single,
            selected: date(),
            on_select: move |next| date.set(next),
            number_of_months: 2,
            paged_navigation: true,
            show_outside_days: false,
            class: CARD,
            class_names: pricing_class_names(),
            day_button_content: DayButtonContent(priced_day),
            disabled: unpriced_days(today),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
