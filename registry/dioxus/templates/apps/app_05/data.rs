pub const TODAY: i32 = 2;

pub const NOW: u16 = 640;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstCalendar {
    pub name: &'static str,
    pub color: &'static str,
}

pub struct FirstEvent {
    pub title: &'static str,
    pub calendar: usize,
    pub day: i32,
    pub start: u16,
    pub end: u16,
    pub place: &'static str,
    pub guests: &'static [&'static str],
}

pub static CALENDARS: [FirstCalendar; 4] = [
    FirstCalendar {
        name: "Studio",
        color: "var(--series-1)",
    },
    FirstCalendar {
        name: "Clients",
        color: "var(--series-2)",
    },
    FirstCalendar {
        name: "Personal",
        color: "var(--series-3)",
    },
    FirstCalendar {
        name: "Travel",
        color: "var(--series-4)",
    },
];

const fn event(
    title: &'static str,
    calendar: usize,
    day: i32,
    start: u16,
    end: u16,
    place: &'static str,
    guests: &'static [&'static str],
) -> FirstEvent {
    FirstEvent {
        title,
        calendar,
        day,
        start,
        end,
        place,
        guests,
    }
}

pub static FIRST_EVENTS: [FirstEvent; 18] = [
    event("Kiln check", 0, 0, 510, 555, "Back workshop", &[]),
    event(
        "Glaze review",
        0,
        0,
        600,
        690,
        "Long table",
        &["Odile Ferrant", "Mateo Ruiz"],
    ),
    event("Dentist", 2, 0, 900, 945, "Quay Street 12", &[]),
    event(
        "Tableware for the harbour inn",
        1,
        1,
        570,
        660,
        "Video call",
        &["Hanne Vogel", "Ravi Menon"],
    ),
    event(
        "Clay delivery",
        0,
        1,
        780,
        810,
        "Loading door",
        &["Mateo Ruiz"],
    ),
    event("Choir", 2, 1, 1110, 1200, "St Brannock hall", &[]),
    event(
        "Throwing class",
        0,
        2,
        540,
        660,
        "Main studio",
        &["Six students"],
    ),
    event(
        "Quote for forty mugs",
        1,
        2,
        630,
        690,
        "Phone",
        &["Hanne Vogel"],
    ),
    event(
        "Lunch with Odile",
        2,
        2,
        750,
        810,
        "The Copper Pot",
        &["Odile Ferrant"],
    ),
    event(
        "Kiln firing starts",
        0,
        2,
        960,
        1020,
        "Back workshop",
        &["Mateo Ruiz"],
    ),
    event("Train to Marlow", 3, 3, 465, 570, "Platform 4", &[]),
    event(
        "Visit the harbour inn",
        1,
        3,
        600,
        750,
        "Harbour inn, Marlow",
        &["Hanne Vogel"],
    ),
    event("Train home", 3, 3, 990, 1095, "Platform 1", &[]),
    event(
        "Unload the kiln",
        0,
        4,
        540,
        630,
        "Back workshop",
        &["Mateo Ruiz"],
    ),
    event(
        "Photos of the new bowls",
        0,
        4,
        660,
        780,
        "Window corner",
        &["Ravi Menon"],
    ),
    event("Swimming", 2, 5, 600, 660, "City baths", &[]),
    event(
        "Plan the winter market",
        1,
        7,
        600,
        660,
        "Long table",
        &["Odile Ferrant"],
    ),
    event(
        "Throwing class",
        0,
        9,
        540,
        660,
        "Main studio",
        &["Six students"],
    ),
];
