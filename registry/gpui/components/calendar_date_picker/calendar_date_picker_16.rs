use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection};
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn date_input_look() -> Look {
    Look::new().peer("peer").pl_8().tabular()
}

fn icon_slot_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .flex()
        .w_8()
        .items_center()
        .justify_center()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

fn day_of(selection: &DaySelection) -> Option<CalendarDate> {
    match selection {
        DaySelection::Single(day) => *day,
        _ => None,
    }
}

pub struct CalendarDatePicker16 {
    key: Key,
}

component!(CalendarDatePicker16);
ndekoui_gpui::default_new!(CalendarDatePicker16);

#[allow(dead_code)]
impl CalendarDatePicker16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let today = use_hook(window, cx, clock_today);
        let month = use_signal(window, cx, || today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));
        let input_value = use_signal(window, cx, || today.iso_string());
        let select_day = {
            let date = date.clone();
            let input_value = input_value.clone();
            let month = month.clone();
            move |next: DaySelection| {
                let day = day_of(&next);
                let Some(day) = day else {
                    input_value.set(String::new());
                    date.set(DaySelection::Single(None));
                    return;
                };
                date.set(DaySelection::Single(Some(day)));
                month.set(day);
                input_value.set(day.iso_string());
            }
        };
        let type_date = {
            let date = date.clone();
            let input_value = input_value.clone();
            let month = month.clone();
            move |value: String| {
                let typed = CalendarDate::parse_iso(&value);
                input_value.set(value);
                let Some(typed) = typed else {
                    date.set(DaySelection::Single(None));
                    return;
                };
                date.set(DaySelection::Single(Some(typed)));
                month.set(typed);
            }
        };

        div()
            .look(card_look())
            .child(
                AnimatedCalendar::new(today)
                    .look(Look::new().p_2())
                    .mode(DayPickerMode::Single)
                    .selected(date())
                    .on_select(select_day)
                    .month(month())
                    .on_month_change(move |next| month.set(next)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .pt_1()
                            .pb_3(),
                    )
                    .child(
                        Label::new()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .r#for(id.clone())
                            .child("Enter date"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().flex_grow_1())
                            .child(
                                Input::new()
                                    .look(date_input_look())
                                    .id(id.clone())
                                    .r#type("date")
                                    .value(input_value())
                                    .on_value_change(type_date),
                            )
                            .child(
                                div()
                                    .look(icon_slot_look())
                                    .child(CalendarIcon::new().look(Look::new().size_4())),
                            ),
                    ),
            )
    }
}
