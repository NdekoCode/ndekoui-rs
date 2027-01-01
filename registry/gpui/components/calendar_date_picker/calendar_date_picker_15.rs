use gpui::ClickEvent;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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

const WEEKS_BACK: i64 = 28;

pub struct CalendarDatePicker15 {
    key: Key,
}

component!(CalendarDatePicker15);
ndekoui_gpui::default_new!(CalendarDatePicker15);

#[allow(dead_code)]
impl CalendarDatePicker15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let four_weeks_ago = today.add_days(-WEEKS_BACK);
        let month = use_signal(window, cx, || four_weeks_ago);
        let date = use_signal(window, cx, || DaySelection::Single(Some(four_weeks_ago)));
        let select_today = {
            let date = date.clone();
            let month = month.clone();
            move |_: ClickEvent| {
                let current = clock_today();
                date.set(DaySelection::Single(Some(current)));
                month.set(current);
            }
        };

        div()
            .look(card_look())
            .child(
                AnimatedCalendar::new(today)
                    .mode(DayPickerMode::Single)
                    .selected(date())
                    .on_select(move |next| date.set(next))
                    .month(month())
                    .on_month_change(move |next| month.set(next)),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_2().mb_1())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(select_today)
                    .child("Today"),
            )
    }
}
