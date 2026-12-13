//! A month to pick a day from, with a dot on the days that hold events.

use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{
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
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    #[prop(into)] selected: Signal<Moment>,
    #[prop(into)] on_select: Callback<Moment>,
    /// The month on screen, when the parent follows it.
    #[prop(into, optional)]
    month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] on_month_change: Option<Callback<CalendarDate>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let modifiers = Signal::derive(move || events.with(|events| busy_modifiers_of(events)));
    let modifier_classes = vec![(BUSY.to_string(), BUSY_MARK.to_string())];
    let selection = Signal::derive(move || {
        let day = day_of(selected.get());
        DaySelection::Single(Some(day))
    });
    let pick = move |selection: DaySelection| {
        if let Some(day) = picked_day_of(selection) {
            on_select.run(start_of(day));
        }
    };
    let first_month = day_of(selected.get_untracked());
    let today = day_of(now());
    view! {
        <Calendar
            mode=DayPickerMode::Single
            required=true
            selected=selection
            on_select=pick
            today=today
            month=month
            nostrip:on_month_change=on_month_change
            default_month=first_month
            modifiers=modifiers
            modifiers_class_names=modifier_classes
            class_names=compact_class_names()
            class=class
        />
    }
    .into_any()
}
