//! The five calendars of the sidebar and fictional events filed in them.

use ndekoui_dioxus::date::CalendarDate;

use crate::components::event_calendar::parts::calendar_time::{day_of, now};
use crate::components::event_calendar::parts::sample_events::{
    AllDay, Details, Timed, all_day, all_day_event, all_hands, details, sprint_reviews, timed,
    timed_event, timed_event_on,
};
use crate::components::event_calendar::parts::types::{
    CalendarEvent, EventColor, EventColorOption,
};

/// Each calendar owns one colour, so the colour picked in the dialog files
/// the event: the dialog offers these names as its colours.
pub const CALENDARS: &[EventColorOption] = &[
    EventColorOption {
        value: EventColor::Info,
        label: "Work",
    },
    EventColorOption {
        value: EventColor::Primary,
        label: "Team rituals",
    },
    EventColorOption {
        value: EventColor::Success,
        label: "Personal",
    },
    EventColorOption {
        value: EventColor::Warning,
        label: "Deadlines",
    },
    EventColorOption {
        value: EventColor::Destructive,
        label: "Out of office",
    },
];

const STANDUP_DAYS: [i64; 4] = [-1, 0, 1, 2];

const STANDUP: Details = details("Team standup", EventColor::Primary, "Room 2B", "");

/// One event of a calendar, timed or over whole days.
enum Listed {
    Timed(Timed),
    AllDay(AllDay),
}

const WORK: &[Listed] = &[
    Listed::Timed(timed(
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
    )),
    Listed::Timed(timed(
        "hiring-sync",
        details("Hiring sync", EventColor::Info, "Video call", ""),
        -1,
        14.0,
        15.0,
    )),
    Listed::Timed(timed(
        "customer-call",
        details("Customer call", EventColor::Info, "Video call", ""),
        2,
        15.0,
        15.75,
    )),
    Listed::Timed(timed(
        "weekly-planning",
        details("Weekly planning", EventColor::Info, "Room 2B", ""),
        6,
        10.0,
        11.0,
    )),
    Listed::Timed(timed(
        "partner-workshop",
        details("Partner workshop", EventColor::Info, "Marketing floor", ""),
        9,
        10.0,
        15.5,
    )),
    Listed::AllDay(all_day(
        "board",
        details(
            "Board meeting",
            EventColor::Info,
            "Grand conference centre",
            "",
        ),
        17,
        17,
    )),
    Listed::Timed(timed(
        "user-interviews",
        details("User interviews", EventColor::Info, "Research room", ""),
        21,
        11.0,
        12.0,
    )),
    Listed::AllDay(all_day(
        "quarterly-planning",
        details("Quarterly planning", EventColor::Info, "Main hall", ""),
        -2,
        -2,
    )),
];

/// The team's events after the standups.
const TEAM: &[Listed] = &[
    Listed::Timed(timed(
        "critique",
        details(
            "Design critique",
            EventColor::Primary,
            "Studio",
            "Onboarding screens, second round",
        ),
        1,
        10.0,
        11.5,
    )),
    Listed::Timed(timed(
        "retro",
        details("Sprint retro", EventColor::Primary, "Room 2B", ""),
        -6,
        10.0,
        11.0,
    )),
    Listed::AllDay(all_day(
        "launch-week",
        details(
            "Launch week",
            EventColor::Primary,
            "",
            "The new release goes live",
        ),
        3,
        5,
    )),
];

const PERSONAL: &[Listed] = &[
    Listed::Timed(timed(
        "climbing-0",
        details("Climbing gym", EventColor::Success, "", ""),
        0,
        18.0,
        19.0,
    )),
    Listed::Timed(timed(
        "climbing-1",
        details("Climbing gym", EventColor::Success, "", ""),
        -3,
        18.0,
        19.0,
    )),
    Listed::Timed(timed(
        "lunch",
        details("Lunch with Mila", EventColor::Success, "Harbour cafe", ""),
        1,
        12.5,
        13.5,
    )),
    Listed::Timed(timed(
        "dentist",
        details("Dentist", EventColor::Success, "", ""),
        3,
        8.0,
        8.75,
    )),
    Listed::Timed(timed(
        "friends-dinner",
        details("Dinner with friends", EventColor::Success, "Old mill", ""),
        7,
        19.5,
        22.0,
    )),
    Listed::Timed(timed(
        "piano",
        details("Piano lesson", EventColor::Success, "", ""),
        10,
        18.0,
        19.0,
    )),
];

const DEADLINES: &[Listed] = &[
    Listed::Timed(timed(
        "budget-sign-off",
        details("Budget sign-off", EventColor::Warning, "", ""),
        -1,
        16.0,
        16.5,
    )),
    Listed::AllDay(all_day(
        "quarter-report",
        details("Quarter report due", EventColor::Warning, "", ""),
        -9,
        -9,
    )),
    Listed::AllDay(all_day(
        "expenses",
        details("Expense reports due", EventColor::Warning, "", ""),
        4,
        4,
    )),
    Listed::AllDay(all_day(
        "freeze",
        details("Release freeze", EventColor::Warning, "", ""),
        8,
        8,
    )),
    Listed::AllDay(all_day(
        "renewals",
        details("Contract renewals due", EventColor::Warning, "", ""),
        12,
        12,
    )),
];

const AWAY: &[Listed] = &[
    Listed::Timed(Timed {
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
    }),
    Listed::AllDay(all_day(
        "offsite",
        details(
            "Team offsite",
            EventColor::Destructive,
            "Lakeside lodge",
            "",
        ),
        15,
        16,
    )),
    Listed::AllDay(all_day(
        "day-off",
        details("Day off", EventColor::Destructive, "", ""),
        26,
        26,
    )),
    Listed::AllDay(all_day(
        "conference",
        details("Conference trip", EventColor::Destructive, "", ""),
        -45,
        -43,
    )),
    Listed::AllDay(all_day(
        "leave",
        details("Annual leave", EventColor::Destructive, "", ""),
        -200,
        -191,
    )),
];

fn event_of(today: CalendarDate, listed: &Listed) -> CalendarEvent {
    match listed {
        Listed::Timed(spec) => timed_event(today, spec),
        Listed::AllDay(spec) => all_day_event(today, spec),
    }
}

fn events_of(today: CalendarDate, listed: &[Listed]) -> Vec<CalendarEvent> {
    let events = listed.iter().map(|spec| event_of(today, spec));
    events.collect()
}

fn standups_of(today: CalendarDate) -> Vec<CalendarEvent> {
    let standups = STANDUP_DAYS.into_iter().map(|offset| {
        let id = format!("standup-{offset}");
        let day = today.add_days(offset);
        timed_event_on(id, &STANDUP, day, day, 9.5, 9.75)
    });
    standups.collect()
}

/// Fictional events around today, filed in the five calendars of the sidebar.
pub fn build_calendar_events() -> Vec<CalendarEvent> {
    let today = day_of(now());
    let work = events_of(today, WORK);
    let standups = standups_of(today);
    let team = events_of(today, TEAM);
    let personal = events_of(today, PERSONAL);
    let deadlines = events_of(today, DEADLINES);
    let away = events_of(today, AWAY);
    let reviews = sprint_reviews(today);
    let gatherings = all_hands(today);
    [
        work, standups, team, personal, deadlines, away, reviews, gatherings,
    ]
    .concat()
}
