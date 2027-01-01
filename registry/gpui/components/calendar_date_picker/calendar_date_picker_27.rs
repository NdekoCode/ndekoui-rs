use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection, format_long_date};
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

const EMPTY_LABEL: &str = "Pick a date";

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
    let has_date = matches!(selection, DaySelection::Single(Some(_)));
    !has_date
}

fn date_label_of(selection: &DaySelection) -> String {
    let DaySelection::Single(Some(date)) = selection else {
        return EMPTY_LABEL.to_string();
    };
    format_long_date(*date)
}

fn empty_tone_of(is_empty: bool) -> Look {
    if is_empty {
        return empty_tone_look();
    }
    Look::new()
}

pub struct CalendarDatePicker27 {
    key: Key,
}

component!(CalendarDatePicker27);
ndekoui_gpui::default_new!(CalendarDatePicker27);

#[allow(dead_code)]
impl CalendarDatePicker27 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker27 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(None));
        let label = date.with(date_label_of);
        let is_empty = date.with(is_empty_of);
        let label_tone = empty_tone_of(is_empty);
        let trigger = sized_trigger_look();

        div()
            .look(field_look())
            .child(Label::new().r#for(id.clone()).child("Date picker"))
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
                                    .mode(DayPickerMode::Single)
                                    .selected(date())
                                    .on_select(move |next| date.set(next)),
                            ),
                    ),
            )
    }
}
