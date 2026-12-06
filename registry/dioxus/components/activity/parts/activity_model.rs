use super::glyphs::{PriorityId, StatusId};
use super::time::{day_key_of, day_label_of};

/// The property a change touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityField {
    Status,
    Assignee,
    Estimate,
    Priority,
    Due,
    Label,
}

/// One side of a change: the value its property held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeValue {
    Status(StatusId),
    /// The id of a person.
    Person(&'static str),
    /// An estimate, in minutes.
    Minutes(usize),
    Priority(PriorityId),
    /// A due date, `2026-11-07`.
    Day(&'static str),
    /// The id of a label.
    Label(&'static str),
}

/// A property going from one value to another. A side that is `None` was
/// empty: a change with only `to` sets the property, one with only `from`
/// clears it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityChange {
    pub field: ActivityField,
    pub from: Option<ChangeValue>,
    pub to: Option<ChangeValue>,
}

/// A change that sets an empty property.
pub const fn set_to(field: ActivityField, to: ChangeValue) -> ActivityChange {
    ActivityChange {
        field,
        from: None,
        to: Some(to),
    }
}

/// A change that replaces a value with another.
pub const fn changed(field: ActivityField, from: ChangeValue, to: ChangeValue) -> ActivityChange {
    ActivityChange {
        field,
        from: Some(from),
        to: Some(to),
    }
}

/// What an event is about: a property, the task's creation or a comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    Created,
    Comment,
    Status,
    Assignee,
    Estimate,
    Priority,
    Due,
    Label,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventBody {
    Created,
    Change(ActivityChange),
    /// The text of the comment.
    Comment(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityEvent {
    pub id: &'static str,
    pub actor_id: &'static str,
    pub at: &'static str,
    pub body: EventBody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
}

pub const TASK_KEY: &str = "MOS-214";

pub const LABELS: [Label; 3] = [
    Label {
        id: "billing",
        name: "Billing",
        color: "var(--info)",
    },
    Label {
        id: "reports",
        name: "Reports",
        color: "var(--success)",
    },
    Label {
        id: "api",
        name: "API",
        color: "var(--warning)",
    },
];

pub fn label_of(id: &str) -> Label {
    let mut candidates = LABELS.iter();
    let found = candidates.find(|label| label.id == id);
    found.copied().unwrap_or(LABELS[0])
}

pub const TASK_HISTORY: [ActivityEvent; 12] = [
    ActivityEvent {
        id: "e1",
        actor_id: "sana",
        at: "2026-11-03T09:12:00",
        body: EventBody::Created,
    },
    ActivityEvent {
        id: "e2",
        actor_id: "sana",
        at: "2026-11-03T09:13:00",
        body: EventBody::Change(set_to(
            ActivityField::Priority,
            ChangeValue::Priority(PriorityId::High),
        )),
    },
    ActivityEvent {
        id: "e3",
        actor_id: "sana",
        at: "2026-11-03T09:13:00",
        body: EventBody::Change(set_to(ActivityField::Label, ChangeValue::Label("billing"))),
    },
    ActivityEvent {
        id: "e4",
        actor_id: "mei",
        at: "2026-11-04T10:05:00",
        body: EventBody::Change(set_to(ActivityField::Assignee, ChangeValue::Person("leo"))),
    },
    ActivityEvent {
        id: "e5",
        actor_id: "leo",
        at: "2026-11-04T10:20:00",
        body: EventBody::Change(set_to(ActivityField::Estimate, ChangeValue::Minutes(240))),
    },
    ActivityEvent {
        id: "e6",
        actor_id: "leo",
        at: "2026-11-04T14:02:00",
        body: EventBody::Change(changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::Todo),
            ChangeValue::Status(StatusId::InProgress),
        )),
    },
    ActivityEvent {
        id: "e7",
        actor_id: "leo",
        at: "2026-11-04T16:40:00",
        body: EventBody::Comment(
            "The first pass exports the visible columns only. The totals row comes next.",
        ),
    },
    ActivityEvent {
        id: "e8",
        actor_id: "leo",
        at: "2026-11-05T09:31:00",
        body: EventBody::Change(changed(
            ActivityField::Estimate,
            ChangeValue::Minutes(240),
            ChangeValue::Minutes(360),
        )),
    },
    ActivityEvent {
        id: "e9",
        actor_id: "leo",
        at: "2026-11-05T09:32:00",
        body: EventBody::Change(set_to(ActivityField::Due, ChangeValue::Day("2026-11-07"))),
    },
    ActivityEvent {
        id: "e10",
        actor_id: "leo",
        at: "2026-11-05T10:18:00",
        body: EventBody::Change(changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::InProgress),
            ChangeValue::Status(StatusId::InReview),
        )),
    },
    ActivityEvent {
        id: "e11",
        actor_id: "amara",
        at: "2026-11-05T10:24:00",
        body: EventBody::Change(set_to(
            ActivityField::Assignee,
            ChangeValue::Person("tomas"),
        )),
    },
    ActivityEvent {
        id: "e12",
        actor_id: "tomas",
        at: "2026-11-05T10:52:00",
        body: EventBody::Comment(
            "Reviewing now. Dates come out in the account time zone, as the ticket asks.",
        ),
    },
];

pub fn kind_of_field(field: ActivityField) -> ActivityKind {
    match field {
        ActivityField::Status => ActivityKind::Status,
        ActivityField::Assignee => ActivityKind::Assignee,
        ActivityField::Estimate => ActivityKind::Estimate,
        ActivityField::Priority => ActivityKind::Priority,
        ActivityField::Due => ActivityKind::Due,
        ActivityField::Label => ActivityKind::Label,
    }
}

pub fn kind_of(event: &ActivityEvent) -> ActivityKind {
    match event.body {
        EventBody::Created => ActivityKind::Created,
        EventBody::Change(change) => kind_of_field(change.field),
        EventBody::Comment(_) => ActivityKind::Comment,
    }
}

/// The change an event makes, for an event that changes a property.
pub fn change_of(event: &ActivityEvent) -> Option<ActivityChange> {
    let EventBody::Change(change) = event.body else {
        return None;
    };
    Some(change)
}

/// The text of a comment, for a comment.
pub fn comment_of(event: &ActivityEvent) -> Option<&'static str> {
    let EventBody::Comment(body) = event.body else {
        return None;
    };
    Some(body)
}

/// The events of one day, under its label.
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityDay {
    pub key: String,
    pub label: String,
    pub events: Vec<ActivityEvent>,
}

/// The events grouped by day, each group in the order the events come.
pub fn days_of(events: &[ActivityEvent]) -> Vec<ActivityDay> {
    let mut days: Vec<ActivityDay> = Vec::new();
    for event in events {
        let key = day_key_of(event.at);
        let last = days.last_mut();
        let same_day = last.filter(|day| day.key == key);
        if let Some(day) = same_day {
            day.events.push(*event);
            continue;
        }
        let label = day_label_of(event.at);
        let events = vec![*event];
        days.push(ActivityDay { key, label, events });
    }
    days
}

pub fn newest_first(events: &[ActivityEvent]) -> Vec<ActivityEvent> {
    let mut sorted = events.to_vec();
    sorted.sort_by(|first, second| second.at.cmp(first.at));
    sorted
}
