pub const PRODUCT_NAME: &str = "Rowanfield";

pub const PREVIEW_PASSWORD: &str = "Meadow2046";

pub const CHECK_MS: u64 = 1000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Figure {
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DayLoad {
    pub day: &'static str,
    pub share: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Shift {
    pub crew: &'static str,
    pub job: &'static str,
    pub start: u32,
    pub length: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Job {
    pub title: &'static str,
    pub owner: &'static str,
    pub status: &'static str,
}

pub const FIGURES: [Figure; 3] = [
    Figure {
        label: "Jobs today",
        value: "18",
    },
    Figure {
        label: "On time",
        value: "94%",
    },
    Figure {
        label: "Quotes to send",
        value: "7",
    },
];

pub const WEEK: [DayLoad; 7] = [
    DayLoad {
        day: "Mon",
        share: 52,
    },
    DayLoad {
        day: "Tue",
        share: 68,
    },
    DayLoad {
        day: "Wed",
        share: 94,
    },
    DayLoad {
        day: "Thu",
        share: 74,
    },
    DayLoad {
        day: "Fri",
        share: 81,
    },
    DayLoad {
        day: "Sat",
        share: 34,
    },
    DayLoad {
        day: "Sun",
        share: 18,
    },
];

pub const SHIFTS: [Shift; 5] = [
    Shift {
        crew: "North crew",
        job: "Boiler service",
        start: 4,
        length: 34,
    },
    Shift {
        crew: "Harbour crew",
        job: "Roof survey",
        start: 22,
        length: 46,
    },
    Shift {
        crew: "Mill crew",
        job: "Window fitting",
        start: 10,
        length: 58,
    },
    Shift {
        crew: "Night crew",
        job: "Pump repair",
        start: 56,
        length: 38,
    },
    Shift {
        crew: "West crew",
        job: "Meter change",
        start: 38,
        length: 30,
    },
];

pub const JOBS: [Job; 5] = [
    Job {
        title: "Replace the pump at 4 Quarry Lane",
        owner: "Ines Hallorand",
        status: "On site",
    },
    Job {
        title: "Survey the roof of the old mill",
        owner: "Tomas Wrenbury",
        status: "Planned",
    },
    Job {
        title: "Fit six windows, Orchard House",
        owner: "Adaeze Fennimore",
        status: "On site",
    },
    Job {
        title: "Yearly service, Harbour Road",
        owner: "Piet Lomanck",
        status: "Done",
    },
    Job {
        title: "Quote for the school hall",
        owner: "Ines Hallorand",
        status: "Planned",
    },
];

pub const VIEWS: [&str; 3] = ["Overview", "Schedule", "Jobs"];
