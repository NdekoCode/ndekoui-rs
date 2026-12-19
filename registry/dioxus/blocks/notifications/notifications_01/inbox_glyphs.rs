use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    AtSignIcon, BookmarkIcon, CheckIcon, CircleAlertIcon, CircleDashedIcon, MessageCircleIcon,
    UserIcon,
};

use crate::components::ui::avatar::Avatar;

use super::data::{IssueTypeId, NotificationKind, Person};

const GEM_STROKE: f64 = 2.5;

const BADGE_STROKE: f64 = 2.25;

const BADGE: &str = "inline-flex size-4 items-center justify-center rounded-full";

/// How an issue type shows: its name, its colour and its glyph.
struct IssueTypeMeta {
    name: &'static str,
    color: &'static str,
    glyph: fn() -> Element,
}

fn task_glyph() -> Element {
    rsx! {
        CheckIcon { stroke_width: GEM_STROKE, class: "size-2.5" }
    }
}

fn bug_glyph() -> Element {
    rsx! {
        CircleAlertIcon { stroke_width: GEM_STROKE, class: "size-2.5" }
    }
}

fn story_glyph() -> Element {
    rsx! {
        BookmarkIcon { stroke_width: GEM_STROKE, class: "size-2.5" }
    }
}

fn issue_type_meta_of(issue_type: IssueTypeId) -> IssueTypeMeta {
    match issue_type {
        IssueTypeId::Task => IssueTypeMeta {
            name: "Task",
            color: "var(--info)",
            glyph: task_glyph,
        },
        IssueTypeId::Bug => IssueTypeMeta {
            name: "Bug",
            color: "var(--destructive)",
            glyph: bug_glyph,
        },
        IssueTypeId::Story => IssueTypeMeta {
            name: "Story",
            color: "var(--success)",
            glyph: story_glyph,
        },
    }
}

/// A small coloured plate that names an issue type with its glyph.
#[component]
pub fn IssueTypeGem(issue_type: IssueTypeId) -> Element {
    let meta = issue_type_meta_of(issue_type);
    let gem_style = format!("--gem:{}", meta.color);
    rsx! {
        span {
            role: "img",
            aria_label: meta.name,
            style: gem_style,
            class: "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px]",
            {(meta.glyph)()}
        }
    }
}

fn kind_glyph_of(kind: NotificationKind) -> Element {
    match kind {
        NotificationKind::Mention => rsx! {
            AtSignIcon { stroke_width: BADGE_STROKE, class: "size-2.5" }
        },
        NotificationKind::Comment => rsx! {
            MessageCircleIcon { stroke_width: BADGE_STROKE, class: "size-2.5" }
        },
        NotificationKind::Assigned => rsx! {
            UserIcon { stroke_width: BADGE_STROKE, class: "size-2.5" }
        },
        NotificationKind::Status => rsx! {
            CircleDashedIcon { stroke_width: BADGE_STROKE, class: "size-2.5" }
        },
    }
}

fn badge_material_of(kind: NotificationKind) -> &'static str {
    if kind == NotificationKind::Mention {
        return "chip-3d [--chip:var(--primary)]";
    }
    "keycap-3d text-muted-foreground"
}

/// A sender's face with the kind of the notification on its lower corner.
#[component]
pub fn SenderAvatar(person: Person, kind: NotificationKind) -> Element {
    let badge_class = cn(&[BADGE, badge_material_of(kind)]);
    rsx! {
        span { class: "relative inline-flex shrink-0",
            Avatar { class: "size-7", seed: person.name }
            span {
                aria_hidden: "true",
                class: "bg-popover absolute -end-1.5 -bottom-1.5 inline-flex rounded-full p-0.5",
                span { class: badge_class, {kind_glyph_of(kind)} }
            }
        }
    }
}
