//! Fictional events around today, spread so the day, week, month, year and
//! agenda views all have some.

use ndekoui_leptos::date::CalendarDate;

use super::calendar_time::{Moment, at_time, day_of, end_of, now, start_of};
use super::constants::WEEK_STARTS_ON;
use super::types::{CalendarEvent, EventColor};

const THURSDAY: u32 = 4;
const TUESDAY: u32 = 2;
const SPRINT_WEEKS: i64 = 2;
const MINUTES_PER_HOUR: f64 = 60.0;

/// What a sample event says about itself.
pub struct Details {
    title: &'static str,
    color: EventColor,
    location: &'static str,
    description: &'static str,
}

/// A timed event on `day`, from and to hours written as numbers: 9.5 is
/// 9:30. `end_day` is for an event that ends on a later day.
pub struct Timed {
    pub id: &'static str,
    pub details: Details,
    pub day: i64,
    pub end_day: Option<i64>,
    pub from: f64,
    pub to: f64,
}

/// An event over the whole days from `first` to `last`, as offsets from today.
pub struct AllDay {
    id: &'static str,
    details: Details,
    first: i64,
    last: i64,
}

/// A time on a day, from hours written as a number: 14.75 is 2:45 pm.
fn hour_on(day: CalendarDate, hour: f64) -> Moment {
    let whole_hours = hour.floor();
    let fraction = hour - whole_hours;
    let minutes = (fraction * MINUTES_PER_HOUR).round();
    at_time(day, whole_hours as i64, minutes as i64)
}

fn event_of(id: String, details: &Details, start: Moment, end: Moment) -> CalendarEvent {
    CalendarEvent {
        id,
        title: details.title.to_string(),
        description: details.description.to_string(),
        start,
        end,
        all_day: false,
        color: details.color,
        location: details.location.to_string(),
    }
}

pub fn timed_event_on(
    id: String,
    details: &Details,
    day: CalendarDate,
    end_day: CalendarDate,
    from: f64,
    to: f64,
) -> CalendarEvent {
    let start = hour_on(day, from);
    let end = hour_on(end_day, to);
    event_of(id, details, start, end)
}

pub fn timed_event(today: CalendarDate, spec: &Timed) -> CalendarEvent {
    let day = today.add_days(spec.day);
    let end_offset = spec.end_day.unwrap_or(spec.day);
    let end_day = today.add_days(end_offset);
    let id = spec.id.to_string();
    timed_event_on(id, &spec.details, day, end_day, spec.from, spec.to)
}

pub fn all_day_event(today: CalendarDate, spec: &AllDay) -> CalendarEvent {
    let first = today.add_days(spec.first);
    let last = today.add_days(spec.last);
    let start = start_of(first);
    let end = end_of(last);
    let id = spec.id.to_string();
    let mut event = event_of(id, &spec.details, start, end);
    event.all_day = true;
    event
}

/// The same weekday every few weeks, from `first_step` to `last_step` steps around today's week.
fn every_few_weeks(
    today: CalendarDate,
    weekday: u32,
    weeks_apart: i64,
    first_step: i64,
    last_step: i64,
) -> Vec<CalendarDate> {
    let week_start = today.start_of_week(WEEK_STARTS_ON);
    let offset = i64::from(weekday) - i64::from(WEEK_STARTS_ON);
    let anchor = week_start.add_days(offset);
    (first_step..=last_step)
        .map(|step| anchor.add_weeks(step * weeks_apart))
        .collect()
}

/// The first given weekday of each month, from `first_month` to `last_month` months around today.
fn first_weekday_of_months(
    today: CalendarDate,
    weekday: u32,
    first_month: i32,
    last_month: i32,
) -> Vec<CalendarDate> {
    let mut days = Vec::new();
    for step in first_month..=last_month {
        let month_start = today.add_months(step).start_of_month();
        let offset = (weekday + 7 - month_start.weekday()) % 7;
        let day = month_start.add_days(i64::from(offset));
        days.push(day);
    }
    days
}

pub const fn details(
    title: &'static str,
    color: EventColor,
    location: &'static str,
    description: &'static str,
) -> Details {
    Details {
        title,
        color,
        location,
        description,
    }
}

pub const fn timed(id: &'static str, details: Details, day: i64, from: f64, to: f64) -> Timed {
    Timed {
        id,
        details,
        day,
        end_day: None,
        from,
        to,
    }
}

pub const fn all_day(id: &'static str, details: Details, first: i64, last: i64) -> AllDay {
    AllDay {
        id,
        details,
        first,
        last,
    }
}

const TIMED: &[Timed] = &[
    timed(
        "standup-0",
        details("Team standup", EventColor::Primary, "Room 2B", ""),
        0,
        9.5,
        9.75,
    ),
    timed(
        "roadmap",
        details(
            "Roadmap review",
            EventColor::Info,
            "Room 4A",
            "Priorities for the next two quarters",
        ),
        0,
        11.0,
        12.5,
    ),
    timed(
        "interview",
        details(
            "Interview: product designer",
            EventColor::Warning,
            "Video call",
            "",
        ),
        0,
        14.0,
        15.0,
    ),
    timed(
        "one-on-one",
        details("1:1 with Tomasz", EventColor::Success, "Corner booth", ""),
        0,
        16.5,
        17.0,
    ),
    timed(
        "standup-1",
        details("Team standup", EventColor::Primary, "Room 2B", ""),
        1,
        9.5,
        9.75,
    ),
    timed(
        "critique",
        details(
            "Design critique",
            EventColor::Warning,
            "Studio",
            "Onboarding screens, second round",
        ),
        1,
        10.0,
        11.5,
    ),
    timed(
        "client-lunch",
        details(
            "Lunch with a client",
            EventColor::Success,
            "Harbour cafe",
            "",
        ),
        1,
        12.5,
        13.75,
    ),
    timed(
        "customer-call",
        details("Customer call", EventColor::Info, "Video call", ""),
        2,
        15.0,
        15.75,
    ),
    timed(
        "budget",
        details("Budget review", EventColor::Warning, "Room 4A", ""),
        -1,
        15.0,
        16.0,
    ),
];

const ALL_DAY_FIRST: &[AllDay] = &[
    all_day(
        "quarterly-planning",
        details("Quarterly planning", EventColor::Info, "Main hall", ""),
        -2,
        -2,
    ),
    all_day(
        "launch-week",
        details(
            "Launch week",
            EventColor::Primary,
            "",
            "The new release goes live",
        ),
        3,
        5,
    ),
];

const SUMMIT: Timed = Timed {
    id: "summit",
    details: details(
        "Customer summit",
        EventColor::Destructive,
        "Riverside centre",
        "",
    ),
    day: 4,
    end_day: Some(5),
    from: 14.5,
    to: 14.75,
};

const TIMED_LATER: &[Timed] = &[
    timed(
        "weekly-planning",
        details("Weekly planning", EventColor::Info, "Room 2B", ""),
        6,
        10.0,
        11.0,
    ),
    timed(
        "retro",
        details("Sprint retro", EventColor::Primary, "Room 2B", ""),
        -6,
        10.0,
        11.0,
    ),
    timed(
        "deadline",
        details(
            "Project deadline",
            EventColor::Warning,
            "Office",
            "Final deliverables are due",
        ),
        -9,
        13.0,
        15.5,
    ),
];

const FREEZE: AllDay = all_day(
    "freeze",
    details("Release freeze", EventColor::Destructive, "", ""),
    8,
    8,
);

const TIMED_AFTER_FREEZE: &[Timed] = &[
    timed(
        "workshop",
        details(
            "Marketing workshop",
            EventColor::Success,
            "Marketing floor",
            "",
        ),
        9,
        10.0,
        15.5,
    ),
    timed(
        "renewals",
        details("Contract renewals", EventColor::Warning, "", ""),
        12,
        13.0,
        14.0,
    ),
];

const ALL_DAY_MIDDLE: &[AllDay] = &[
    all_day(
        "offsite",
        details("Team offsite", EventColor::Success, "Lakeside lodge", ""),
        15,
        16,
    ),
    all_day(
        "board",
        details(
            "Board meeting",
            EventColor::Info,
            "Grand conference centre",
            "",
        ),
        17,
        17,
    ),
];

const INTERVIEWS: Timed = timed(
    "interviews",
    details("User interviews", EventColor::Info, "Research room", ""),
    21,
    11.0,
    12.0,
);

const RESEARCH_SPRINT: Timed = Timed {
    id: "research-sprint",
    details: details(
        "Research sprint",
        EventColor::Destructive,
        "Innovation lab",
        "",
    ),
    day: 26,
    end_day: Some(27),
    from: 9.0,
    to: 17.0,
};

const DINNER: Timed = timed(
    "year-end-dinner",
    details("Year-end dinner", EventColor::Success, "Old mill", ""),
    38,
    19.0,
    22.0,
);

const ALL_DAY_LAST: &[AllDay] = &[
    all_day(
        "annual-planning",
        details("Annual planning", EventColor::Info, "Main hall", ""),
        -24,
        -23,
    ),
    all_day(
        "security-audit",
        details("Security audit", EventColor::Warning, "", ""),
        -45,
        -43,
    ),
    all_day(
        "hack-week",
        details("Hack week", EventColor::Success, "", ""),
        -200,
        -196,
    ),
];

fn upcoming_events(today: CalendarDate) -> Vec<CalendarEvent> {
    let mut events = Vec::new();
    for spec in TIMED {
        events.push(timed_event(today, spec));
    }
    for spec in ALL_DAY_FIRST {
        events.push(all_day_event(today, spec));
    }
    events.push(timed_event(today, &SUMMIT));
    for spec in TIMED_LATER {
        events.push(timed_event(today, spec));
    }
    events.push(all_day_event(today, &FREEZE));
    for spec in TIMED_AFTER_FREEZE {
        events.push(timed_event(today, spec));
    }
    for spec in ALL_DAY_MIDDLE {
        events.push(all_day_event(today, spec));
    }
    events.push(timed_event(today, &INTERVIEWS));
    events.push(timed_event(today, &RESEARCH_SPRINT));
    events.push(timed_event(today, &DINNER));
    for spec in ALL_DAY_LAST {
        events.push(all_day_event(today, spec));
    }
    events
}

const SPRINT_REVIEW: Details = details("Sprint review", EventColor::Primary, "Room 4A", "");

const ALL_HANDS: Details = details("Company all-hands", EventColor::Info, "Main hall", "");

pub fn sprint_reviews(today: CalendarDate) -> Vec<CalendarEvent> {
    let days = every_few_weeks(today, THURSDAY, SPRINT_WEEKS, -22, 4);
    days.into_iter()
        .enumerate()
        .map(|(index, day)| {
            let id = format!("sprint-review-{index}");
            timed_event_on(id, &SPRINT_REVIEW, day, day, 15.0, 16.0)
        })
        .collect()
}

pub fn all_hands(today: CalendarDate) -> Vec<CalendarEvent> {
    let days = first_weekday_of_months(today, TUESDAY, -11, 2);
    days.into_iter()
        .enumerate()
        .map(|(index, day)| {
            let id = format!("all-hands-{index}");
            timed_event_on(id, &ALL_HANDS, day, day, 16.0, 17.0)
        })
        .collect()
}

/// Fictional events around today, spread so the day, week, month, year and agenda views all have some.
pub fn build_sample_events() -> Vec<CalendarEvent> {
    let today = day_of(now());
    let upcoming = upcoming_events(today);
    let reviews = sprint_reviews(today);
    let gatherings = all_hands(today);
    [upcoming, reviews, gatherings].concat()
}
