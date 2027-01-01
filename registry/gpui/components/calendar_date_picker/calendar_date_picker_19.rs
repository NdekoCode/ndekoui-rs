use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection, Matcher, label_weekday};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::scroll_area::ScrollArea;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

#[derive(Clone)]
struct TimeSlot {
    time: &'static str,
    is_available: bool,
}

const TIME_SLOTS: [TimeSlot; 18] = [
    TimeSlot {
        time: "09:00",
        is_available: false,
    },
    TimeSlot {
        time: "09:30",
        is_available: false,
    },
    TimeSlot {
        time: "10:00",
        is_available: true,
    },
    TimeSlot {
        time: "10:30",
        is_available: true,
    },
    TimeSlot {
        time: "11:00",
        is_available: true,
    },
    TimeSlot {
        time: "11:30",
        is_available: true,
    },
    TimeSlot {
        time: "12:00",
        is_available: false,
    },
    TimeSlot {
        time: "12:30",
        is_available: true,
    },
    TimeSlot {
        time: "13:00",
        is_available: true,
    },
    TimeSlot {
        time: "13:30",
        is_available: true,
    },
    TimeSlot {
        time: "14:00",
        is_available: true,
    },
    TimeSlot {
        time: "14:30",
        is_available: false,
    },
    TimeSlot {
        time: "15:00",
        is_available: false,
    },
    TimeSlot {
        time: "15:30",
        is_available: true,
    },
    TimeSlot {
        time: "16:00",
        is_available: true,
    },
    TimeSlot {
        time: "16:30",
        is_available: true,
    },
    TimeSlot {
        time: "17:00",
        is_available: true,
    },
    TimeSlot {
        time: "17:30",
        is_available: true,
    },
];

fn slot_variant_of(is_picked: bool) -> ButtonVariant {
    if is_picked {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn day_of(selection: &DaySelection) -> Option<CalendarDate> {
    match selection {
        DaySelection::Single(day) => *day,
        _ => None,
    }
}

fn day_heading(date: CalendarDate) -> String {
    let weekday = label_weekday(date);
    let day = date.day();
    format!("{weekday}, {day}")
}

pub struct CalendarDatePicker19 {
    key: Key,
}

component!(CalendarDatePicker19);
ndekoui_gpui::default_new!(CalendarDatePicker19);

#[allow(dead_code)]
impl CalendarDatePicker19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));
        let time = use_signal(window, cx, || None::<&'static str>);
        let pick_day = {
            let date = date.clone();
            let time = time.clone();
            move |next: DaySelection| {
                let day = day_of(&next);
                let Some(day) = day else {
                    return;
                };
                date.set(DaySelection::Single(Some(day)));
                time.set(None);
            }
        };
        let picked = date.with(day_of);
        let shown_day = picked.unwrap_or(today);
        let heading = day_heading(shown_day);
        let picked_time = time();
        let slots = TIME_SLOTS.iter().map(move |slot| {
            let slot_time = slot.time;
            let is_unavailable = !slot.is_available;
            let is_picked = picked_time == Some(slot_time);
            let variant = slot_variant_of(is_picked);
            Button::new()
                .key(slot_time)
                .look(Look::new().w_full().tabular())
                .variant(variant)
                .size(ButtonSize::Sm)
                .on_click({
                    let slot_time = slot_time;
                    let time = time.clone();
                    move |_| time.set(Some(slot_time))
                })
                .disabled(is_unavailable)
                .child(slot_time)
                .into_any_element()
        });

        div().look(card_look()).child(
            div()
                .look(Look::new().flex().max_sm(|look| look.flex_col()))
                .child(
                    AnimatedCalendar::new(today)
                        .look(Look::new().p_2().sm(|look| look.pr_5()))
                        .mode(DayPickerMode::Single)
                        .selected(date())
                        .on_select(pick_day)
                        .disabled(vec![Matcher::Before(today)]),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .w_full()
                                .max_sm(|look| look.h_48())
                                .sm(|look| look.w_40()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .border_color(theme().border)
                                        .absolute()
                                        .inset_0()
                                        .py_4()
                                        .max_sm(|look| look.hairline_t()),
                                )
                                .child(
                                    ScrollArea::new()
                                        .look(
                                            Look::new()
                                                .border_color(theme().border)
                                                .h_full()
                                                .sm(|look| look.hairline_l()),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_3())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .h_5()
                                                                .flex_shrink_0()
                                                                .items_center()
                                                                .px_5()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(heading),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .grid()
                                                                .gap_1p5()
                                                                .px_5()
                                                                .max_sm(|look| look.grid_cols(2)),
                                                        )
                                                        .children(slots),
                                                ),
                                        ),
                                ),
                        ),
                ),
        )
    }
}
