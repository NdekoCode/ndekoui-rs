use gpui::ClickEvent;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, DaySelection, Matcher};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

struct RangePreset {
    label: &'static str,
    range_from: fn(CalendarDate) -> DateRange,
}

fn today_only(today: CalendarDate) -> DateRange {
    DateRange::new(today, today)
}

fn yesterday_only(today: CalendarDate) -> DateRange {
    let yesterday = today.add_days(-1);
    DateRange::new(yesterday, yesterday)
}

fn last_seven_days_of(today: CalendarDate) -> DateRange {
    let first = today.add_days(-6);
    DateRange::new(first, today)
}

fn last_thirty_days_of(today: CalendarDate) -> DateRange {
    let first = today.add_days(-29);
    DateRange::new(first, today)
}

fn month_to_date_of(today: CalendarDate) -> DateRange {
    let first = today.start_of_month();
    DateRange::new(first, today)
}

fn last_month_of(today: CalendarDate) -> DateRange {
    let previous_month = today.add_months(-1);
    let first = previous_month.start_of_month();
    let last = previous_month.end_of_month();
    DateRange::new(first, last)
}

fn year_to_date_of(today: CalendarDate) -> DateRange {
    let first = today.start_of_year();
    DateRange::new(first, today)
}

fn last_year_of(today: CalendarDate) -> DateRange {
    let previous_year = today.add_years(-1);
    let first = previous_year.start_of_year();
    let this_year = today.start_of_year();
    let last = this_year.add_days(-1);
    DateRange::new(first, last)
}

const RANGE_PRESETS: [RangePreset; 8] = [
    RangePreset {
        label: "Today",
        range_from: today_only,
    },
    RangePreset {
        label: "Yesterday",
        range_from: yesterday_only,
    },
    RangePreset {
        label: "Last 7 days",
        range_from: last_seven_days_of,
    },
    RangePreset {
        label: "Last 30 days",
        range_from: last_thirty_days_of,
    },
    RangePreset {
        label: "Month to date",
        range_from: month_to_date_of,
    },
    RangePreset {
        label: "Last month",
        range_from: last_month_of,
    },
    RangePreset {
        label: "Year to date",
        range_from: year_to_date_of,
    },
    RangePreset {
        label: "Last year",
        range_from: last_year_of,
    },
];

fn has_range(selection: &DaySelection) -> bool {
    matches!(selection, DaySelection::Range(Some(_)))
}

fn end_of_range(range: DateRange, today: CalendarDate) -> CalendarDate {
    let end = range.to.or(range.from);
    end.unwrap_or(today)
}

pub struct CalendarDatePicker21 {
    key: Key,
}

component!(CalendarDatePicker21);
ndekoui_gpui::default_new!(CalendarDatePicker21);

#[allow(dead_code)]
impl CalendarDatePicker21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let month = use_signal(window, cx, || today);
        let range = use_signal(window, cx, || {
            DaySelection::Range(Some(last_seven_days_of(today)))
        });
        let pick_range = {
            let range = range.clone();
            move |next: DaySelection| {
                let is_range = has_range(&next);
                if !is_range {
                    return;
                }
                range.set(next);
            }
        };
        let presets = RANGE_PRESETS.iter().map({
            let month = month.clone();
            let range = range.clone();
            let today = today.clone();
            move |preset| {
                let range_from = preset.range_from;
                let apply = {
                    let month = month.clone();
                    let range = range.clone();
                    let today = today.clone();
                    move |_: ClickEvent| {
                        let preset_range = range_from(today);
                        let end = end_of_range(preset_range, today);
                        range.set(DaySelection::Range(Some(preset_range)));
                        month.set(end);
                    }
                };
                Button::new()
                    .key(preset.label)
                    .look(Look::new().w_full().justify_start())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(apply)
                    .child(preset.label)
                    .into_any_element()
            }
        });

        div().look(card_look()).child(
            div()
                .look(Look::new().flex().max_sm(|look| look.flex_col()))
                .child(
                    div()
                        .look(
                            Look::new()
                                .border_color(theme().border)
                                .relative()
                                .py_4()
                                .max_sm(|look| look.hairline_t().order(1))
                                .sm(|look| look.w_32()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .border_color(theme().border)
                                        .h_full()
                                        .sm(|look| look.hairline_r()),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().px_2())
                                        .children(presets),
                                ),
                        ),
                )
                .child(
                    AnimatedCalendar::new(today)
                        .look(Look::new().p_2())
                        .mode(DayPickerMode::Range)
                        .selected(range())
                        .on_select(pick_range)
                        .month(month())
                        .on_month_change(move |next| month.set(next))
                        .disabled(vec![Matcher::After(today)]),
                ),
        )
    }
}
