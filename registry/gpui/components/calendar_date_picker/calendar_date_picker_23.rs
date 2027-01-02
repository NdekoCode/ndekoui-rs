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
        .max_md(|look| look.before(|look| look.left_2().right_2().top_neg_4().h(theme().hairline)))
        .md(|look| look.before(|look| look.top_2().bottom_2().left_neg_4().w(theme().hairline)))
}

fn three_months() -> Vec<(DayPickerPart, Look)> {
    vec![
        (
            DayPickerPart::Months,
            Look::new()
                .flex_row()
                .flex_wrap()
                .justify_center()
                .gap_x_8()
                .gap_y_4(),
        ),
        (DayPickerPart::Month, separated_month_look()),
    ]
}

fn next_forty_eight_days(today: CalendarDate) -> DaySelection {
    let end = today.add_days(48);
    let range = DateRange::new(today, end);
    DaySelection::Range(Some(range))
}

pub struct CalendarDatePicker23 {
    key: Key,
}

component!(CalendarDatePicker23);
ndekoui_gpui::default_new!(CalendarDatePicker23);

#[allow(dead_code)]
impl CalendarDatePicker23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker23 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let range = use_signal(window, cx, || next_forty_eight_days(today));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Range)
            .selected(range())
            .on_select(move |next| range.set(next))
            .number_of_months(3_u32)
            .paged_navigation(true)
            .show_outside_days(false)
            .class_names(three_months())
    }
}
