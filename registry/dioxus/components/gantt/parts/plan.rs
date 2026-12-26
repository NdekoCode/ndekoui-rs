#![allow(dead_code, reason = "each item uses only some of the plan pieces")]

use ndekoui_dioxus::date::CalendarDate;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAYS: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Zoom {
    Day,
    #[default]
    Week,
    Month,
}

impl Zoom {
    pub const ALL: [Self; 3] = [Self::Day, Self::Week, Self::Month];

    pub fn label(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Week => "Week",
            Self::Month => "Month",
        }
    }

    pub fn from_label(label: &str) -> Self {
        let found = Self::ALL.into_iter().find(|zoom| zoom.label() == label);
        found.unwrap_or_default()
    }

    pub fn day_width(self) -> f64 {
        match self {
            Self::Day => 38.0,
            Self::Week => 13.0,
            Self::Month => 5.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub id: &'static str,
    pub name: &'static str,
    pub who: &'static str,
    pub color: &'static str,
    pub start: i64,
    pub length: i64,
    pub progress: u32,
    pub is_milestone: bool,
    pub after: &'static [&'static str],
}

impl Plan {
    pub const fn new(id: &'static str, name: &'static str, start: i64, length: i64) -> Self {
        Self {
            id,
            name,
            who: "",
            color: "var(--series-1)",
            start,
            length,
            progress: 0,
            is_milestone: false,
            after: &[],
        }
    }

    pub const fn milestone(id: &'static str, name: &'static str, start: i64) -> Self {
        let plan = Self::new(id, name, start, 1);
        Self {
            is_milestone: true,
            ..plan
        }
    }

    pub const fn by(self, who: &'static str) -> Self {
        Self { who, ..self }
    }

    pub const fn color(self, color: &'static str) -> Self {
        Self { color, ..self }
    }

    pub const fn progress(self, progress: u32) -> Self {
        Self { progress, ..self }
    }

    pub const fn after(self, after: &'static [&'static str]) -> Self {
        Self { after, ..self }
    }

    pub fn end(self) -> i64 {
        self.start + self.length
    }

    pub fn moved(self, by: i64, days: i64) -> Self {
        let latest = days - self.length;
        let start = (self.start + by).clamp(0, latest.max(0));
        Self { start, ..self }
    }

    pub fn stretched(self, by: i64, days: i64) -> Self {
        let longest = days - self.start;
        let length = (self.length + by).clamp(1, longest.max(1));
        Self { length, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub day: i64,
    pub length: i64,
    pub label: &'static str,
    pub number: u32,
    pub has_number: bool,
}

pub fn date_at(first: i64, day: i64) -> CalendarDate {
    CalendarDate::from_days_since_epoch(first + day)
}

pub fn month_of(date: CalendarDate) -> &'static str {
    let index = date.month() as usize - 1;
    MONTHS[index]
}

pub fn day_text(first: i64, day: i64) -> String {
    let date = date_at(first, day);
    let number = date.day();
    let month = month_of(date);
    format!("{number} {month}")
}

pub fn span_text(first: i64, plan: Plan) -> String {
    let from = day_text(first, plan.start);
    if plan.length <= 1 {
        return from;
    }
    let to = day_text(first, plan.end() - 1);
    format!("{from} to {to}")
}

pub fn is_weekend(first: i64, day: i64) -> bool {
    let weekday = date_at(first, day).weekday();
    weekday == 0 || weekday == 6
}

fn starts_tick(zoom: Zoom, date: CalendarDate) -> bool {
    match zoom {
        Zoom::Day => true,
        Zoom::Week => date.weekday() == 1,
        Zoom::Month => date.day() == 1,
    }
}

fn tick_label_of(zoom: Zoom, date: CalendarDate) -> &'static str {
    let month = month_of(date);
    match zoom {
        Zoom::Day => WEEKDAYS[date.weekday() as usize],
        Zoom::Week => &month[..3],
        Zoom::Month => month,
    }
}

pub fn ticks_of(zoom: Zoom, first: i64, days: i64) -> Vec<Tick> {
    let mut ticks: Vec<Tick> = Vec::new();
    for day in 0..days {
        let date = date_at(first, day);
        let is_start = day == 0 || starts_tick(zoom, date);
        if !is_start {
            if let Some(tick) = ticks.last_mut() {
                tick.length += 1;
            }
            continue;
        }
        ticks.push(Tick {
            day,
            length: 1,
            label: tick_label_of(zoom, date),
            number: date.day(),
            has_number: zoom != Zoom::Month,
        });
    }
    ticks
}

pub fn weekends_of(zoom: Zoom, first: i64, days: i64) -> Vec<i64> {
    if zoom == Zoom::Month {
        return Vec::new();
    }
    (0..days).filter(|day| is_weekend(first, *day)).collect()
}

pub fn plan_named(plans: &[Plan], id: &str) -> Option<Plan> {
    plans.iter().find(|plan| plan.id == id).copied()
}

pub fn earliest_start(plans: &[Plan], plan: Plan) -> i64 {
    let needed = plan.after.iter().filter_map(|id| plan_named(plans, id));
    let ends = needed.map(|needed| needed.end());
    ends.max().unwrap_or_default()
}

pub fn is_too_early(plans: &[Plan], plan: Plan) -> bool {
    plan.start < earliest_start(plans, plan)
}

pub fn pushed(plans: &[Plan]) -> Vec<Plan> {
    let mut next = plans.to_vec();
    for index in 0..next.len() {
        let earliest = earliest_start(&next, next[index]);
        let start = next[index].start;
        next[index].start = start.max(earliest);
    }
    next
}

pub fn replaced(plans: &[Plan], changed: Plan) -> Vec<Plan> {
    let mut next = plans.to_vec();
    if let Some(plan) = next.iter_mut().find(|plan| plan.id == changed.id) {
        *plan = changed;
    }
    next
}
