//! A month to pick a day from, with a dot on the days that hold events.

use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    CustomModifier, DayPickerMode, DayPickerPart, DaySelection, Matcher,
};

use crate::components::ui::calendar::Calendar;

use super::calendar_time::{Moment, day_of, now, start_of};
use super::types::CalendarEvent;
use super::utils::event_day_counts_of;

/// A small dot under the number of a day with events, light on the picked day.
const BUSY_MARK: &str = concat!(
    "*:before:pointer-events-none *:before:absolute *:before:bottom-1 *:before:start-1/2 *:before:size-[3px] *:before:-translate-x-1/2 *:before:rounded-full *:before:bg-foreground/40 ",
    "[&[data-selected]>*]:before:bg-primary-foreground/70",
);

const BUSY: &str = "busy";

fn compact_class_names() -> Vec<(DayPickerPart, String)> {
    vec![
        (DayPickerPart::MonthCaption, "mx-8 h-8".to_string()),
        (DayPickerPart::Weekday, "size-8".to_string()),
        (DayPickerPart::Day, "size-8".to_string()),
        (DayPickerPart::DayButton, "size-8".to_string()),
    ]
}

fn busy_modifiers_of(events: &[CalendarEvent]) -> Vec<CustomModifier> {
    let counts = event_day_counts_of(events);
    let busy_days = counts
        .keys()
        .filter_map(|key| CalendarDate::parse_iso(key))
        .collect::<Vec<CalendarDate>>();
    let busy = CustomModifier {
        name: BUSY.to_string(),
        matchers: vec![Matcher::Dates(busy_days)],
    };
    vec![busy]
}

fn picked_day_of(selection: DaySelection) -> Option<CalendarDate> {
    let DaySelection::Single(picked) = selection else {
        return None;
    };
    picked
}

/// A month to pick a day from, with a dot on the days that hold events.
#[component]
pub fn MiniMonth(
    events: Vec<CalendarEvent>,
    selected: Moment,
    on_select: EventHandler<Moment>,
    /// The month on screen, when the parent follows it.
    month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let modifiers = busy_modifiers_of(&events);
    let modifier_classes = vec![(BUSY.to_string(), BUSY_MARK.to_string())];
    let selection = DaySelection::Single(Some(day_of(selected)));
    let pick = move |selection: DaySelection| {
        if let Some(day) = picked_day_of(selection) {
            on_select.call(start_of(day));
        }
    };
    let first_month = use_hook(|| day_of(selected));
    let today = use_hook(|| day_of(now()));
    rsx! {
        Calendar {
            mode: DayPickerMode::Single,
            required: true,
            selected: selection,
            on_select: pick,
            today,
            month,
            on_month_change,
            default_month: first_month,
            modifiers,
            modifiers_class_names: modifier_classes,
            class_names: compact_class_names(),
            class,
        }
    }
}
