use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection};
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::{ControlSize, control_recipe};
use crate::components::ui::label::Label;
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use super::parts::swap_text::SwapText;

fn field_look() -> Look {
    Look::new().flex().w_full().max_w_80().flex_col().gap_1p5()
}

fn trigger_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .text_left()
        .when_data("popup-open", |look| {
            look.border_color(theme().foreground.opacity(0.3))
        })
}

const EMPTY_LABEL: &str = "Pick a date range";

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn empty_tone_look() -> Look {
    Look::new().text_color(theme().muted_foreground.opacity(0.75))
}

fn icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("group", |look| look.text_color(theme().foreground))
}

fn sized_trigger_look() -> Look {
    let size = ControlSize::Default.look();
    cn([control_recipe(), size, trigger_look()])
}

fn is_empty_of(selection: &DaySelection) -> bool {
    let range = selection.range();
    let from = range.and_then(|range| range.from);
    from.is_none()
}

fn short_month_of(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    SHORT_MONTH_NAMES[index as usize]
}

fn day_label_of(date: CalendarDate) -> String {
    let month = short_month_of(date);
    let day = date.day();
    let year = date.year();
    format!("{month} {day:02}, {year}")
}

fn range_label_of(selection: &DaySelection) -> String {
    let Some(range) = selection.range() else {
        return EMPTY_LABEL.to_string();
    };
    let Some(from) = range.from else {
        return EMPTY_LABEL.to_string();
    };
    let from_label = day_label_of(from);
    let Some(to) = range.to else {
        return from_label;
    };
    let to_label = day_label_of(to);
    format!("{from_label} - {to_label}")
}

fn empty_tone_of(is_empty: bool) -> Look {
    if is_empty {
        return empty_tone_look();
    }
    Look::new()
}

pub struct CalendarDatePicker28 {
    key: Key,
}

component!(CalendarDatePicker28);
ndekoui_gpui::default_new!(CalendarDatePicker28);

#[allow(dead_code)]
impl CalendarDatePicker28 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker28 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let today = use_hook(window, cx, clock_today);
        let range = use_signal(window, cx, || DaySelection::Range(None));
        let label = range.with(range_label_of);
        let is_empty = range.with(is_empty_of);
        let label_tone = empty_tone_of(is_empty);
        let trigger = sized_trigger_look();

        div()
            .look(field_look())
            .child(Label::new().r#for(id.clone()).child("Date range picker"))
            .child(
                Popover::new()
                    .child(
                        PopoverTrigger::new()
                            .look(trigger)
                            .id(id.clone())
                            .child(SwapText::new().look(label_tone).text(label))
                            .child(CalendarIcon::new().look(icon_look())),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w_auto().p_2())
                            .align(Align::Start)
                            .child(
                                AnimatedCalendar::new(today)
                                    .mode(DayPickerMode::Range)
                                    .selected(range())
                                    .on_select(move |next| range.set(next)),
                            ),
                    ),
            )
    }
}
