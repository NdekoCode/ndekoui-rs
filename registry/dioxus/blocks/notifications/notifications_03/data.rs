use crate::components::ui::badge::BadgeVariant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoticeTone {
    Warning,
    Error,
    Info,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceId {
    Calendar,
    Import,
    Invites,
}

#[derive(Clone, Copy, PartialEq)]
pub struct NoticeText {
    pub title: &'static str,
    pub line: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub struct NoticeData {
    pub id: &'static str,
    pub source_id: SourceId,
    pub tone: NoticeTone,
    pub open: NoticeText,
    pub resolved: NoticeText,
    pub action: &'static str,
    pub working_action: &'static str,
    pub recovery_link: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SourceState {
    pub label: &'static str,
    pub variant: BadgeVariant,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Source {
    pub id: SourceId,
    pub name: &'static str,
    pub detail: &'static str,
    pub open: SourceState,
    pub resolved: SourceState,
}

pub const TEAM_NAME: &str = "Mossline Web";

pub const WORKING_DURATION_MS: u64 = 1400;

pub const NOTICES: &[NoticeData] = &[
    NoticeData {
        id: "calendar-paused",
        source_id: SourceId::Calendar,
        tone: NoticeTone::Warning,
        open: NoticeText {
            title: "Calendar feed paused",
            line: "The feed stopped answering at 09:40, so later events are missing from plans",
        },
        resolved: NoticeText {
            title: "Calendar feed reconnected",
            line: "Events from 09:40 onward are back in plans",
        },
        action: "Reconnect",
        working_action: "Reconnecting",
        recovery_link: "Check the calendar feed",
    },
    NoticeData {
        id: "import-failed",
        source_id: SourceId::Import,
        tone: NoticeTone::Error,
        open: NoticeText {
            title: "Member import failed",
            line: "Row 214 of members.csv has no email address, so nobody was imported",
        },
        resolved: NoticeText {
            title: "Members imported",
            line: "47 members joined Mossline Web and row 214 was skipped",
        },
        action: "Import without row 214",
        working_action: "Importing",
        recovery_link: "Check the import",
    },
    NoticeData {
        id: "invites-pending",
        source_id: SourceId::Invites,
        tone: NoticeTone::Info,
        open: NoticeText {
            title: "Two invitations are still pending",
            line: "Tomás and Mei have not joined Mossline Web yet",
        },
        resolved: NoticeText {
            title: "Invitations sent again",
            line: "Tomás and Mei will get a new email in a minute",
        },
        action: "Resend invites",
        working_action: "Sending",
        recovery_link: "Check the invitations",
    },
];

pub const SOURCES: &[Source] = &[
    Source {
        id: SourceId::Calendar,
        name: "Calendar feed",
        detail: "Studio bookings, every 5 minutes",
        open: SourceState {
            label: "Paused",
            variant: BadgeVariant::Warning,
        },
        resolved: SourceState {
            label: "Connected",
            variant: BadgeVariant::Success,
        },
    },
    Source {
        id: SourceId::Import,
        name: "Member import",
        detail: "members.csv, uploaded today",
        open: SourceState {
            label: "Failed",
            variant: BadgeVariant::Destructive,
        },
        resolved: SourceState {
            label: "Finished",
            variant: BadgeVariant::Success,
        },
    },
    Source {
        id: SourceId::Invites,
        name: "Invitations",
        detail: "Sent on Monday",
        open: SourceState {
            label: "2 pending",
            variant: BadgeVariant::Info,
        },
        resolved: SourceState {
            label: "Sent again",
            variant: BadgeVariant::Info,
        },
    },
];
