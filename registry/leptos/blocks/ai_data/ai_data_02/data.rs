use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonId {
    You,
    Maya,
    Jonas,
}

impl PersonId {
    /// The value React gives the person, read by the calendar toggles.
    pub fn value(self) -> &'static str {
        match self {
            Self::You => "you",
            Self::Maya => "maya",
            Self::Jonas => "jonas",
        }
    }
}

pub struct Person {
    pub id: PersonId,
    pub name: &'static str,
    /// How the person is named in a sentence: You, Maya.
    pub short_name: &'static str,
    /// Whose event it is: your, Maya's.
    pub possessive: &'static str,
    pub series: SeriesSlot,
}

pub static PEOPLE: [Person; 3] = [
    Person {
        id: PersonId::You,
        name: "Lena Brandt",
        short_name: "You",
        possessive: "your",
        series: SeriesSlot::One,
    },
    Person {
        id: PersonId::Maya,
        name: "Maya Okafor",
        short_name: "Maya",
        possessive: "Maya's",
        series: SeriesSlot::Two,
    },
    Person {
        id: PersonId::Jonas,
        name: "Jonas Weber",
        short_name: "Jonas",
        possessive: "Jonas's",
        series: SeriesSlot::Three,
    },
];

pub fn person_of(id: PersonId) -> &'static Person {
    let person = PEOPLE.iter().find(|candidate| candidate.id == id);
    person.unwrap_or(&PEOPLE[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayId {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
}

impl DayId {
    /// The value React gives the day, read by the day picker.
    pub fn value(self) -> &'static str {
        match self {
            Self::Mon => "mon",
            Self::Tue => "tue",
            Self::Wed => "wed",
            Self::Thu => "thu",
            Self::Fri => "fri",
        }
    }
}

pub struct Day {
    pub id: DayId,
    pub label: &'static str,
    pub name: &'static str,
    pub date: u32,
}

/// One invented working week. Monday is today.
pub static DAYS: [Day; 5] = [
    Day {
        id: DayId::Mon,
        label: "Mon",
        name: "Monday",
        date: 16,
    },
    Day {
        id: DayId::Tue,
        label: "Tue",
        name: "Tuesday",
        date: 17,
    },
    Day {
        id: DayId::Wed,
        label: "Wed",
        name: "Wednesday",
        date: 18,
    },
    Day {
        id: DayId::Thu,
        label: "Thu",
        name: "Thursday",
        date: 19,
    },
    Day {
        id: DayId::Fri,
        label: "Fri",
        name: "Friday",
        date: 20,
    },
];

pub const TODAY: DayId = DayId::Mon;

pub const WEEK_LABEL: &str = "Nov 16 to 20";

pub fn day_of(id: DayId) -> &'static Day {
    let day = DAYS.iter().find(|candidate| candidate.id == id);
    day.unwrap_or(&DAYS[0])
}

pub fn day_index_of(id: DayId) -> usize {
    let index = DAYS.iter().position(|candidate| candidate.id == id);
    index.unwrap_or_default()
}

const HOUR: i32 = 60;

/// The calendar shows the working day, in minutes since midnight.
pub const DAY_START: i32 = 9 * HOUR;

pub const DAY_END: i32 = 18 * HOUR;

pub const HOURS: [i32; 9] = [9, 10, 11, 12, 13, 14, 15, 16, 17];

/// 9:00, 13:30: one clock for every time on the block.
pub fn clock_of(minutes: i32) -> String {
    let hours = minutes.div_euclid(HOUR);
    let rest = minutes.rem_euclid(HOUR);
    format!("{hours}:{rest:02}")
}

pub fn time_range_of(start: i32, end: i32) -> String {
    let from = clock_of(start);
    let to = clock_of(end);
    format!("{from} to {to}")
}

const fn at(hours: i32, minutes: i32) -> i32 {
    hours * HOUR + minutes
}

pub struct CalendarEvent {
    pub id: &'static str,
    pub person: PersonId,
    pub day: DayId,
    pub start: i32,
    pub end: i32,
    pub title: &'static str,
}

/// Invented meetings of three invented people.
pub static EVENTS: [CalendarEvent; 22] = [
    CalendarEvent {
        id: "you-planning",
        person: PersonId::You,
        day: DayId::Mon,
        start: at(9, 30),
        end: at(10, 30),
        title: "Weekly planning",
    },
    CalendarEvent {
        id: "you-budget",
        person: PersonId::You,
        day: DayId::Mon,
        start: at(14, 0),
        end: at(15, 0),
        title: "Budget review",
    },
    CalendarEvent {
        id: "you-customer",
        person: PersonId::You,
        day: DayId::Tue,
        start: at(11, 0),
        end: at(12, 0),
        title: "Customer call",
    },
    CalendarEvent {
        id: "you-roadmap",
        person: PersonId::You,
        day: DayId::Wed,
        start: at(9, 0),
        end: at(10, 0),
        title: "Roadmap sync",
    },
    CalendarEvent {
        id: "you-pricing",
        person: PersonId::You,
        day: DayId::Wed,
        start: at(15, 0),
        end: at(16, 30),
        title: "Pricing workshop",
    },
    CalendarEvent {
        id: "you-hiring",
        person: PersonId::You,
        day: DayId::Thu,
        start: at(9, 30),
        end: at(10, 30),
        title: "Hiring panel",
    },
    CalendarEvent {
        id: "you-one-to-one",
        person: PersonId::You,
        day: DayId::Thu,
        start: at(13, 30),
        end: at(14, 30),
        title: "One to one with Priya",
    },
    CalendarEvent {
        id: "you-rehearsal",
        person: PersonId::You,
        day: DayId::Fri,
        start: at(11, 0),
        end: at(12, 0),
        title: "Demo rehearsal",
    },
    CalendarEvent {
        id: "you-week-review",
        person: PersonId::You,
        day: DayId::Fri,
        start: at(15, 0),
        end: at(16, 0),
        title: "Week review",
    },
    CalendarEvent {
        id: "maya-design-review",
        person: PersonId::Maya,
        day: DayId::Mon,
        start: at(10, 0),
        end: at(11, 30),
        title: "Design review",
    },
    CalendarEvent {
        id: "maya-crit",
        person: PersonId::Maya,
        day: DayId::Tue,
        start: at(9, 0),
        end: at(10, 0),
        title: "Design crit",
    },
    CalendarEvent {
        id: "maya-interviews",
        person: PersonId::Maya,
        day: DayId::Tue,
        start: at(14, 0),
        end: at(16, 0),
        title: "User interviews",
    },
    CalendarEvent {
        id: "maya-brand",
        person: PersonId::Maya,
        day: DayId::Wed,
        start: at(11, 0),
        end: at(12, 0),
        title: "Brand sync",
    },
    CalendarEvent {
        id: "maya-prototype",
        person: PersonId::Maya,
        day: DayId::Thu,
        start: at(14, 0),
        end: at(15, 30),
        title: "Prototype review",
    },
    CalendarEvent {
        id: "maya-friday-review",
        person: PersonId::Maya,
        day: DayId::Fri,
        start: at(9, 0),
        end: at(10, 0),
        title: "Design review",
    },
    CalendarEvent {
        id: "maya-lunch",
        person: PersonId::Maya,
        day: DayId::Fri,
        start: at(13, 0),
        end: at(14, 0),
        title: "Lunch and learn",
    },
    CalendarEvent {
        id: "jonas-supplier",
        person: PersonId::Jonas,
        day: DayId::Mon,
        start: at(13, 0),
        end: at(14, 0),
        title: "Supplier call",
    },
    CalendarEvent {
        id: "jonas-forecast",
        person: PersonId::Jonas,
        day: DayId::Tue,
        start: at(10, 0),
        end: at(11, 0),
        title: "Sales forecast",
    },
    CalendarEvent {
        id: "jonas-pipeline",
        person: PersonId::Jonas,
        day: DayId::Wed,
        start: at(14, 0),
        end: at(15, 0),
        title: "Pipeline review",
    },
    CalendarEvent {
        id: "jonas-standup",
        person: PersonId::Jonas,
        day: DayId::Thu,
        start: at(9, 0),
        end: at(9, 30),
        title: "Standup",
    },
    CalendarEvent {
        id: "jonas-thursday-supplier",
        person: PersonId::Jonas,
        day: DayId::Thu,
        start: at(16, 0),
        end: at(17, 30),
        title: "Supplier call",
    },
    CalendarEvent {
        id: "jonas-quarter",
        person: PersonId::Jonas,
        day: DayId::Fri,
        start: at(14, 0),
        end: at(15, 0),
        title: "Quarter close",
    },
];

/// Questions a person can send with one press. The first one is the one the
/// demonstration types.
pub const EXAMPLES: [&str; 3] = [
    "45 minutes with Maya and Jonas before the weekend",
    "An hour with Jonas tomorrow afternoon",
    "30 minutes with everyone on Wednesday morning",
];
