use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{
    CustomModifier, DayPickerMode, DayPickerPart, DaySelection, Matcher,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar::Calendar;

use super::calendar_time::{Moment, day_of, now, start_of};
use super::types::CalendarEvent;
use super::utils::event_day_counts_of;

fn busy_dot_look() -> Look {
    Look::new()
        .absolute()
        .bottom_1()
        .left(relative(0.5))
        .size(px(3.0))
        .translate_x(relative(-0.5))
        .rounded_full()
}

/// A dot under the number of a day that has events.
fn busy_mark_look() -> Look {
    let dot = busy_dot_look().bg(theme().foreground.opacity(0.4));
    let dot_on_primary = busy_dot_look().bg(theme().primary_foreground.opacity(0.7));
    Look::new()
        .children_look(|look| look.before(|_| dot))
        .when_data("selected", |look| {
            look.children_look(|look| look.before(|_| dot_on_primary))
        })
}

const BUSY: &str = "busy";

fn compact_class_names() -> Vec<(DayPickerPart, Look)> {
    vec![
        (DayPickerPart::MonthCaption, Look::new().mx_8().h_8()),
        (DayPickerPart::Weekday, Look::new().size_8()),
        (DayPickerPart::Day, Look::new().size_8()),
        (DayPickerPart::DayButton, Look::new().size_8()),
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

pub struct MiniMonth {
    key: Key,
    events: Vec<CalendarEvent>,
    selected: Moment,
    on_select: EventHandler<Moment>,
    month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    look: Option<Look>,
}

component!(MiniMonth);

#[allow(dead_code)]
impl MiniMonth {
    #[track_caller]
    pub fn new(events: Vec<CalendarEvent>) -> Self {
        Self {
            key: Key::here(),
            events,
            selected: 0,
            on_select: Callback::new(|_| {}),
            month: None,
            on_month_change: None,
            look: None,
        }
    }

    pub fn selected(mut self, selected: Moment) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(Moment) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn month(mut self, month: CalendarDate) -> Self {
        self.month = Some(month);
        self
    }

    pub fn on_month_change(mut self, on_month_change: impl Fn(CalendarDate) + 'static) -> Self {
        self.on_month_change = Some(Callback::new(on_month_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for MiniMonth {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            events,
            selected,
            on_select,
            month,
            on_month_change,
            look,
            ..
        } = self;

        let modifiers = busy_modifiers_of(&events);
        let modifier_looks = vec![(BUSY.to_string(), busy_mark_look())];
        let selection = DaySelection::Single(Some(day_of(selected)));
        let pick = move |selection: DaySelection| {
            if let Some(day) = picked_day_of(selection) {
                on_select.call(start_of(day));
            }
        };
        let first_month = use_hook(window, cx, || day_of(selected));
        let today = use_hook(window, cx, || day_of(now()));
        Calendar::new()
            .look(look.unwrap_or_default())
            .mode(DayPickerMode::Single)
            .required(true)
            .selected(selection)
            .on_select(pick)
            .today(today)
            .when_some(month, |parent, month| parent.month(month))
            .when_some(on_month_change, |parent, on_month_change| {
                parent.on_month_change(move |event| on_month_change.call(event))
            })
            .default_month(first_month)
            .modifiers(modifiers)
            .modifiers_class_names(modifier_looks)
            .class_names(compact_class_names())
    }
}
