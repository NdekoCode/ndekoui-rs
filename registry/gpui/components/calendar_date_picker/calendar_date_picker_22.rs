use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, DayPickerPart, DaySelection};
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

fn separated_month_look() -> Look {
    Look::new()
        .relative()
        .before(|look| look.absolute().bg(theme().border))
        .first(|look| look.before(|look| look.hidden()))
        .max_sm(|look| look.before(|look| look.left_2().right_2().top_neg_4().h(theme().hairline)))
        .sm(|look| look.before(|look| look.top_2().bottom_2().left_neg_4().w(theme().hairline)))
}

fn two_months() -> Vec<(DayPickerPart, Look)> {
    vec![
        (DayPickerPart::Months, Look::new().gap_8()),
        (DayPickerPart::Month, separated_month_look()),
    ]
}

fn next_twenty_five_days(today: CalendarDate) -> DaySelection {
    let end = today.add_days(25);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

pub struct CalendarDatePicker22 {
    key: Key,
}

component!(CalendarDatePicker22);
ndekoui_gpui::default_new!(CalendarDatePicker22);

#[allow(dead_code)]
impl CalendarDatePicker22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker22 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let range = use_signal(window, cx, || next_twenty_five_days(today));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Range)
            .selected(range())
            .on_select(move |next| range.set(next))
            .number_of_months(2_u32)
            .paged_navigation(true)
            .show_outside_days(false)
            .class_names(two_months())
    }
}
