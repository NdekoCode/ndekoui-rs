use gpui::ClickEvent;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection, Matcher};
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

struct Preset {
    label: &'static str,
    date_from: fn(CalendarDate) -> CalendarDate,
}

fn same_day(today: CalendarDate) -> CalendarDate {
    today
}

fn day_before(today: CalendarDate) -> CalendarDate {
    today.add_days(-1)
}

fn week_before(today: CalendarDate) -> CalendarDate {
    today.add_days(-7)
}

fn month_before(today: CalendarDate) -> CalendarDate {
    today.add_months(-1)
}

fn year_before(today: CalendarDate) -> CalendarDate {
    today.add_years(-1)
}

const PRESETS: [Preset; 5] = [
    Preset {
        label: "Today",
        date_from: same_day,
    },
    Preset {
        label: "Yesterday",
        date_from: day_before,
    },
    Preset {
        label: "Last week",
        date_from: week_before,
    },
    Preset {
        label: "Last month",
        date_from: month_before,
    },
    Preset {
        label: "Last year",
        date_from: year_before,
    },
];

fn day_of(selection: &DaySelection) -> Option<CalendarDate> {
    match selection {
        DaySelection::Single(day) => *day,
        _ => None,
    }
}

pub struct CalendarDatePicker20 {
    key: Key,
}

component!(CalendarDatePicker20);
ndekoui_gpui::default_new!(CalendarDatePicker20);

#[allow(dead_code)]
impl CalendarDatePicker20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let month = use_signal(window, cx, || today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));
        let pick_day = {
            let date = date.clone();
            move |next: DaySelection| {
                let day = day_of(&next);
                let Some(day) = day else {
                    return;
                };
                date.set(DaySelection::Single(Some(day)));
            }
        };
        let presets = PRESETS.iter().map({
            let date = date.clone();
            let month = month.clone();
            let today = today.clone();
            move |preset| {
                let date_from = preset.date_from;
                let apply = {
                    let date = date.clone();
                    let month = month.clone();
                    let today = today.clone();
                    move |_: ClickEvent| {
                        let preset_date = date_from(today);
                        date.set(DaySelection::Single(Some(preset_date)));
                        month.set(preset_date);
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
                        .mode(DayPickerMode::Single)
                        .selected(date())
                        .on_select(pick_day)
                        .month(month())
                        .on_month_change(move |next| month.set(next))
                        .disabled(vec![Matcher::After(today)]),
                ),
        )
    }
}
