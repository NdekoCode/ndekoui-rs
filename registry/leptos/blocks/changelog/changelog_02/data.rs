#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    New,
    Improved,
    Fixed,
}

/// The kinds of change a person can narrow the list to, or all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeFilter {
    All,
    Kind(ChangeKind),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub id: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub kind: ChangeKind,
    pub summary: &'static str,
    pub changes: &'static [&'static str],
}

pub struct KindStyle {
    pub label: &'static str,
    pub color: &'static str,
}

/// The chip a kind of change shows.
pub fn kind_style_of(kind: ChangeKind) -> KindStyle {
    match kind {
        ChangeKind::New => KindStyle {
            label: "New",
            color: "var(--primary)",
        },
        ChangeKind::Improved => KindStyle {
            label: "Improved",
            color: "var(--info)",
        },
        ChangeKind::Fixed => KindStyle {
            label: "Fixed",
            color: "var(--success)",
        },
    }
}

/// The id a filter goes by in the toggle group and in the demonstration's presses.
pub fn filter_key_of(filter: TypeFilter) -> &'static str {
    match filter {
        TypeFilter::All => "all",
        TypeFilter::Kind(ChangeKind::New) => "new",
        TypeFilter::Kind(ChangeKind::Improved) => "improved",
        TypeFilter::Kind(ChangeKind::Fixed) => "fixed",
    }
}

pub struct FilterOption {
    pub id: TypeFilter,
    pub label: &'static str,
}

pub const FILTERS: &[FilterOption] = &[
    FilterOption {
        id: TypeFilter::All,
        label: "All",
    },
    FilterOption {
        id: TypeFilter::Kind(ChangeKind::New),
        label: "New",
    },
    FilterOption {
        id: TypeFilter::Kind(ChangeKind::Improved),
        label: "Improved",
    },
    FilterOption {
        id: TypeFilter::Kind(ChangeKind::Fixed),
        label: "Fixed",
    },
];

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub badge: &'static str,
}

pub const SECTION: Section = Section {
    title: "Tidepool changelog",
    description: "What changed in the shared calendar, by month.",
    badge: "Sample release notes",
};

pub const ENTRIES: &[Entry] = &[
    Entry {
        id: "quiet-hours",
        date: "2026-10-27",
        title: "Quiet hours for every teammate",
        kind: ChangeKind::New,
        summary: "Set the hours you do not want invites, and Tidepool proposes other times for the people who write to you.",
        changes: &[
            "Pick your quiet hours once, in your profile",
            "An invite inside them shows a gentle warning to its sender",
            "Suggested times skip them automatically",
        ],
    },
    Entry {
        id: "zone-strip",
        date: "2026-10-14",
        title: "A time zone strip on every invite",
        kind: ChangeKind::Improved,
        summary: "Add up to four cities and see each guest’s local time right on the invite.",
        changes: &[
            "Pick cities such as Kinshasa, Lisbon or Nairobi",
            "Hours outside working time are dimmed",
            "The strip remembers your last four cities",
        ],
    },
    Entry {
        id: "recurring-shift",
        date: "2026-10-06",
        title: "Recurring events keep their place after a clock change",
        kind: ChangeKind::Fixed,
        summary: "A weekly event no longer moves by an hour for people whose region changes its clocks.",
        changes: &[
            "Events follow the time zone of their owner",
            "Existing series were repaired in place",
        ],
    },
    Entry {
        id: "room-search",
        date: "2026-09-23",
        title: "Find a room by what it has",
        kind: ChangeKind::New,
        summary: "Search for a free room that has a screen, a whiteboard or enough chairs.",
        changes: &[
            "Filter by equipment and by seats",
            "Rooms that fit are listed first",
            "Booking a room adds it to the invite",
        ],
    },
    Entry {
        id: "agenda-notes",
        date: "2026-09-09",
        title: "Agenda notes follow the event",
        kind: ChangeKind::Improved,
        summary: "Notes written before a meeting stay with it when it moves to another day.",
        changes: &[
            "Notes carry over when an event is rescheduled",
            "Guests see the latest notes in the invite",
        ],
    },
    Entry {
        id: "holiday-copies",
        date: "2026-09-02",
        title: "Imported calendars no longer double their holidays",
        kind: ChangeKind::Fixed,
        summary: "Public holidays imported from a file are matched with the ones already there.",
        changes: &[
            "Duplicate holidays are merged on import",
            "A summary lists what was merged",
        ],
    },
    Entry {
        id: "weekly-digest",
        date: "2026-08-26",
        title: "A weekly digest of what changed",
        kind: ChangeKind::New,
        summary: "One email on Monday with the events that moved, were added or were cancelled this week.",
        changes: &[
            "Choose the day and the time it arrives",
            "Only your own calendars are included",
            "Turn it off from the email itself",
        ],
    },
    Entry {
        id: "midnight-drag",
        date: "2026-08-18",
        title: "Dragging an event across midnight keeps its length",
        kind: ChangeKind::Fixed,
        summary: "An event dragged past midnight used to lose an hour. It now keeps the length it had.",
        changes: &[
            "The new end time is shown while you drag",
            "Events of a whole day are not affected",
        ],
    },
    Entry {
        id: "arrow-keys",
        date: "2026-08-05",
        title: "Move between days with the arrow keys",
        kind: ChangeKind::Improved,
        summary: "The day view answers to the arrow keys, so a keyboard is enough to plan a week.",
        changes: &[
            "Left and right change the day",
            "Up and down move through the hours",
            "Enter opens the event under the cursor",
        ],
    },
    Entry {
        id: "file-import",
        date: "2026-07-21",
        title: "Bring a calendar in from a file",
        kind: ChangeKind::New,
        summary: "Drop a calendar file and choose which events to keep before anything is added.",
        changes: &[
            "A preview lists every event found in the file",
            "Untick the ones you do not want",
        ],
    },
    Entry {
        id: "declined-flash",
        date: "2026-07-08",
        title: "Declined invites no longer flash back",
        kind: ChangeKind::Fixed,
        summary: "An invite you declined used to appear again for a second before it left the list.",
        changes: &["The list updates once, when the answer is saved"],
    },
];
