use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowRightIcon, CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, MessageCircleIcon,
    PlusIcon, UserIcon,
};

use crate::components::ui::chip::Chip;

use super::activity_model::{
    ActivityChange, ActivityEvent, ActivityField, ActivityKind, ChangeValue, EventBody, label_of,
};
use super::glyphs::{
    PersonAvatar, PriorityGlyph, PriorityId, StatusGlyph, priority_name_of, status_name_of,
};
use super::people::{actor_name_of, person_of};
use super::time::{duration_label_of, short_date_of};

const GLYPH_FRAME: &str = "keycap-3d text-muted-foreground relative flex size-6 shrink-0 items-center justify-center rounded-full [&_svg]:size-3";

const DETAIL: &str = "inline-flex max-w-full flex-wrap items-center gap-x-1.5 gap-y-1 text-[13px]";

const OLD_VALUE: &str = "inline-flex min-w-0 items-center gap-1 align-middle text-muted-foreground";

const REMOVED_VALUE: &str = "inline-flex min-w-0 items-center gap-1 align-middle text-muted-foreground decoration-foreground/30 line-through";

const NEW_VALUE: &str = "inline-flex min-w-0 items-center gap-1 align-middle text-foreground";

/// The icon of a kind; a priority draws its bars, the way the property
/// draws it in a menu.
fn kind_glyph_of(kind: ActivityKind) -> Element {
    match kind {
        ActivityKind::Created => rsx! {
            PlusIcon {}
        },
        ActivityKind::Comment => rsx! {
            MessageCircleIcon {}
        },
        ActivityKind::Status => rsx! {
            CircleDashedIcon {}
        },
        ActivityKind::Assignee => rsx! {
            UserIcon {}
        },
        ActivityKind::Estimate => rsx! {
            ClockIcon {}
        },
        ActivityKind::Due => rsx! {
            CalendarIcon {}
        },
        ActivityKind::Label => rsx! {
            HashIcon {}
        },
        ActivityKind::Priority => rsx! {
            PriorityGlyph { priority: PriorityId::High, class: "text-muted-foreground" }
        },
    }
}

/// The kind of an event on a small key cap, the way the property draws it
/// in a menu.
#[component]
pub fn EventGlyph(kind: ActivityKind, #[props(default)] class: &'static str) -> Element {
    let frame = cn(&[GLYPH_FRAME, class]);
    rsx! {
        span { class: frame, {kind_glyph_of(kind)} }
    }
}

struct Wording {
    changed: &'static str,
    set: &'static str,
    cleared: &'static str,
}

fn wording_of(field: ActivityField) -> Wording {
    match field {
        ActivityField::Status => Wording {
            changed: "changed the status",
            set: "set the status",
            cleared: "cleared the status",
        },
        ActivityField::Assignee => Wording {
            changed: "reassigned the task",
            set: "assigned",
            cleared: "unassigned",
        },
        ActivityField::Estimate => Wording {
            changed: "changed the estimate",
            set: "set the estimate",
            cleared: "cleared the estimate",
        },
        ActivityField::Priority => Wording {
            changed: "changed the priority",
            set: "set the priority",
            cleared: "cleared the priority",
        },
        ActivityField::Due => Wording {
            changed: "moved the due date",
            set: "set the due date",
            cleared: "removed the due date",
        },
        ActivityField::Label => Wording {
            changed: "swapped the label",
            set: "added the label",
            cleared: "removed the label",
        },
    }
}

pub fn verb_of(change: ActivityChange) -> &'static str {
    let wording = wording_of(change.field);
    let has_from = change.from.is_some();
    let has_to = change.to.is_some();
    let is_replacement = has_from && has_to;
    if is_replacement {
        return wording.changed;
    }
    if has_to {
        return wording.set;
    }
    wording.cleared
}

pub fn sentence_of(event: &ActivityEvent) -> &'static str {
    match event.body {
        EventBody::Created => "created the task",
        EventBody::Comment(_) => "commented",
        EventBody::Change(change) => verb_of(change),
    }
}

/// A value drawn the way its property draws it.
fn value_node_of(value: ChangeValue) -> Element {
    match value {
        ChangeValue::Status(status) => rsx! {
            StatusGlyph { status }
            {status_name_of(status)}
        },
        ChangeValue::Priority(priority) => rsx! {
            PriorityGlyph { priority }
            {priority_name_of(priority)}
        },
        ChangeValue::Person(person_id) => {
            let person = person_of(person_id);
            rsx! {
                PersonAvatar { person, class: "size-4 text-[8px]" }
                {person.first_name}
            }
        }
        ChangeValue::Minutes(minutes) => rsx! {
            span { class: "tabular-nums", {duration_label_of(minutes)} }
        },
        ChangeValue::Day(day) => rsx! {
            span { class: "tabular-nums", {short_date_of(day)} }
        },
        ChangeValue::Label(label_id) => {
            let label = label_of(label_id);
            rsx! {
                Chip { color: label.color, {label.name} }
            }
        }
    }
}

/// The old value muted, an arrow, then the new value drawn the way its
/// property draws it.
#[component]
pub fn ChangeDetail(change: ActivityChange, #[props(default)] class: &'static str) -> Element {
    let has_from = change.from.is_some();
    let has_to = change.to.is_some();
    let is_replacement = has_from && has_to;
    let is_removal = has_from && !has_to;
    let replaced = change.from.filter(|_| is_replacement);
    let removed = change.from.filter(|_| is_removal);
    let classes = cn(&[DETAIL, class]);
    rsx! {
        span { class: classes,
            if let Some(from) = replaced {
                span { class: OLD_VALUE, {value_node_of(from)} }
                ArrowRightIcon { class: "text-muted-foreground/70 size-3" }
                span { class: "sr-only", "to" }
            }
            if let Some(from) = removed {
                span { class: REMOVED_VALUE, {value_node_of(from)} }
            }
            if let Some(to) = change.to {
                span { class: NEW_VALUE, {value_node_of(to)} }
            }
        }
    }
}

#[component]
pub fn ActorName(actor_id: &'static str) -> Element {
    rsx! {
        span { class: "text-foreground font-medium", {actor_name_of(actor_id)} }
    }
}
