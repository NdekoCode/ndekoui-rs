#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    New,
    Improved,
    Fixed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub id: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub kind: ChangeKind,
    pub summary: &'static str,
    pub href: &'static str,
}

#[derive(Clone)]
pub struct KindStyle {
    pub label: &'static str,
    pub color: &'static str,
}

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

#[derive(Clone)]
pub struct AppEntry {
    pub name: &'static str,
    pub badge: &'static str,
    pub all_notes_href: &'static str,
}

pub const APP: AppEntry = AppEntry {
    name: "Tidepool",
    badge: "Sample release notes",
    all_notes_href: "#all-release-notes",
};

pub const NOTES: &[Note] = &[
    Note {
        id: "quiet-hours",
        date: "27 Oct",
        title: "Quiet hours for every teammate",
        kind: ChangeKind::New,
        summary: "Invites inside your quiet hours suggest other times.",
        href: "#note-quiet-hours",
    },
    Note {
        id: "zone-strip",
        date: "14 Oct",
        title: "A time zone strip on every invite",
        kind: ChangeKind::Improved,
        summary: "See each guest’s local time, from Kinshasa to Lisbon.",
        href: "#note-zone-strip",
    },
    Note {
        id: "recurring-shift",
        date: "6 Oct",
        title: "Recurring events keep their place",
        kind: ChangeKind::Fixed,
        summary: "A weekly event no longer moves when clocks change.",
        href: "#note-recurring-shift",
    },
    Note {
        id: "room-search",
        date: "23 Sep",
        title: "Find a room by what it has",
        kind: ChangeKind::New,
        summary: "Search free rooms by screen, whiteboard or seats.",
        href: "#note-room-search",
    },
    Note {
        id: "agenda-notes",
        date: "9 Sep",
        title: "Agenda notes follow the event",
        kind: ChangeKind::Improved,
        summary: "Notes stay with a meeting when it moves to another day.",
        href: "#note-agenda-notes",
    },
];

pub const READ_AT_START: &[&str] = &["room-search", "agenda-notes"];
