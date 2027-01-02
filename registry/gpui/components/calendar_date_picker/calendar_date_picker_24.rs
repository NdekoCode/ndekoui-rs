use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{
    DayButtonContent, DayPickerMode, DayPickerPart, DaySelection, Matcher,
};
use ndekoui_gpui::prelude::*;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const GOOD_PRICE_THRESHOLD: i64 = 100;

const PRICED_DAYS: i64 = 180;

const LOWEST_PRICE: i64 = 80;

const PRICE_SPREAD: f64 = 121.0;

const WAVE_STEP: f64 = 12.9898;

const WAVE_SCALE: f64 = 43758.5453;

fn months_look() -> Look {
    Look::new()
        .flex_row()
        .flex_wrap()
        .justify_center()
        .gap_x_8()
        .gap_y_4()
}

fn month_look() -> Look {
    Look::new()
        .relative()
        .before(|look| look.absolute().bg(theme().border))
        .first(|look| look.before(|look| look.hidden()))
        .max_md(|look| look.before(|look| look.left_2().right_2().top_neg_4().h(theme().hairline)))
        .md(|look| look.before(|look| look.top_2().bottom_2().left_neg_4().w(theme().hairline)))
}

fn weekday_look() -> Look {
    Look::new().w_10().sm(|look| look.w_12())
}

fn day_button_look() -> Look {
    Look::new().size_10().sm(|look| look.size_12())
}

fn today_look() -> Look {
    Look::new().children_look(|look| look.after(|look| look.hidden()))
}

fn priced_day_look() -> Look {
    Look::new().flex().flex_col()
}

fn price_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .group_data("group", "selected", |look| {
            look.text_color(theme().primary_foreground.opacity(0.7))
        })
}

fn good_price_look() -> Look {
    Look::new()
        .text_color(theme().success_foreground)
        .group_data("group", "selected", |look| {
            look.text_color(theme().primary_foreground)
        })
}

#[derive(Clone, Copy)]
struct PricesFrom(CalendarDate);

fn pricing_class_names() -> Vec<(DayPickerPart, Look)> {
    vec![
        (DayPickerPart::Months, months_look()),
        (DayPickerPart::Month, month_look()),
        (DayPickerPart::Weekday, weekday_look()),
        (DayPickerPart::DayButton, day_button_look()),
        (DayPickerPart::Today, today_look()),
    ]
}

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

fn price_on(date: CalendarDate, prices: Option<PricesFrom>) -> Option<i64> {
    let PricesFrom(first_day) = prices?;
    let day_index = date.days_since(first_day);
    let is_priced = (0..PRICED_DAYS).contains(&day_index);
    if !is_priced {
        return None;
    }
    Some(price_of_day(day_index))
}

fn unpriced_days(first_day: CalendarDate) -> Vec<Matcher> {
    let last_index = PRICED_DAYS - 1;
    let last_day = first_day.add_days(last_index);
    vec![Matcher::Before(first_day), Matcher::After(last_day)]
}

fn good_price_tone_of(is_good_price: bool) -> Look {
    if is_good_price {
        return good_price_look();
    }
    Look::new()
}

fn price_tag_of(price: i64) -> AnyElement {
    let is_good_price = price < GOOD_PRICE_THRESHOLD;
    let tone = good_price_tone_of(is_good_price);
    let look = cn([price_look(), tone]);
    let text = format!("${price}");

    div().look(look).child(text).into_any_element()
}

struct PricedDay {
    key: Key,
    date: CalendarDate,
}

component!(PricedDay);

impl PricedDay {
    #[track_caller]
    fn new(date: CalendarDate) -> Self {
        Self {
            key: Key::here(),
            date,
        }
    }
}

impl RenderOnce for PricedDay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prices = try_use_context::<PricesFrom>(window, cx);
        let price = price_on(self.date, prices);
        let price_tag = price.map(price_tag_of);
        let day = self.date.day();

        div()
            .look(priced_day_look())
            .child(day.to_string())
            .children(price_tag)
    }
}

fn priced_day(date: CalendarDate) -> AnyElement {
    PricedDay::new(date).into_any_element()
}

pub struct CalendarDatePicker24 {
    key: Key,
}

component!(CalendarDatePicker24);
ndekoui_gpui::default_new!(CalendarDatePicker24);

#[allow(dead_code)]
impl CalendarDatePicker24 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker24 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));

        let root = AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Single)
            .selected(date())
            .on_select(move |next| date.set(next))
            .number_of_months(2)
            .paged_navigation(true)
            .show_outside_days(false)
            .class_names(pricing_class_names())
            .day_button_content(DayButtonContent(priced_day))
            .disabled(unpriced_days(today));
        provide(PricesFrom(today), root)
    }
}
