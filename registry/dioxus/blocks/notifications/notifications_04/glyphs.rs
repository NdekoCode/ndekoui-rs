use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    AtSignIcon, BookmarkIcon, CheckIcon, CircleAlertIcon, CircleCheckIcon, CircleDashedIcon,
    CircleIcon, EclipseIcon, EyeIcon, Icon, IconProps, MessageCircleIcon, UserRoundPlusIcon,
};

use crate::components::ui::avatar::Avatar;

use super::data::{IssueType, NotificationKind, Person, StatusId};

const GEM_STROKE: f64 = 2.5;

const CHIP_STROKE: f64 = 2.25;

/// How an issue type or a status shows: its name, its colour and its glyph.
struct Meta {
    label: &'static str,
    color: &'static str,
    glyph: Icon,
}

/// How the kind of a notification shows on the sender's face.
struct KindMeta {
    color: &'static str,
    glyph: Icon,
}

fn issue_type_meta_of(issue_type: IssueType) -> Meta {
    match issue_type {
        IssueType::Task => Meta {
            label: "Task",
            color: "var(--info)",
            glyph: CheckIcon,
        },
        IssueType::Bug => Meta {
            label: "Bug",
            color: "var(--destructive)",
            glyph: CircleAlertIcon,
        },
        IssueType::Story => Meta {
            label: "Story",
            color: "var(--success)",
            glyph: BookmarkIcon,
        },
    }
}

fn kind_meta_of(kind: NotificationKind) -> KindMeta {
    match kind {
        NotificationKind::Mention { .. } => KindMeta {
            color: "var(--info)",
            glyph: AtSignIcon,
        },
        NotificationKind::Comment { .. } => KindMeta {
            color: "var(--success)",
            glyph: MessageCircleIcon,
        },
        NotificationKind::Assigned { .. } => KindMeta {
            color: "var(--primary)",
            glyph: UserRoundPlusIcon,
        },
        NotificationKind::Status { .. } => KindMeta {
            color: "var(--muted-foreground)",
            glyph: CircleDashedIcon,
        },
    }
}

fn status_meta_of(status: StatusId) -> Meta {
    match status {
        StatusId::Todo => Meta {
            label: "Todo",
            color: "var(--info)",
            glyph: CircleIcon,
        },
        StatusId::InProgress => Meta {
            label: "In progress",
            color: "var(--warning)",
            glyph: EclipseIcon,
        },
        StatusId::InReview => Meta {
            label: "In review",
            color: "var(--primary)",
            glyph: EyeIcon,
        },
        StatusId::Done => Meta {
            label: "Done",
            color: "var(--success)",
            glyph: CircleCheckIcon,
        },
    }
}

fn glyph_of(icon: Icon, stroke_width: f64, class: &'static str) -> Element {
    let props = IconProps {
        class: Some(class.to_string()),
        stroke_width: Some(stroke_width),
        ..IconProps::default()
    };
    icon(props)
}

/// A small coloured plate that names an issue type with its glyph.
#[component]
pub fn IssueTypeGem(issue_type: IssueType) -> Element {
    let meta = issue_type_meta_of(issue_type);
    let gem_style = format!("--gem:{}", meta.color);
    let glyph = glyph_of(meta.glyph, GEM_STROKE, "size-2.5");
    rsx! {
        span {
            role: "img",
            aria_label: meta.label,
            style: gem_style,
            class: "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px]",
            {glyph}
        }
    }
}

/// A person's face, drawn from their name.
#[component]
pub fn PersonAvatar(person: Person, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&["size-7 text-[10px]", class]);
    rsx! {
        Avatar { class: classes, seed: person.name }
    }
}

/// A sender's face with the kind of the notification on its lower corner.
#[component]
pub fn SenderAvatar(person: Person, kind: NotificationKind) -> Element {
    let meta = kind_meta_of(kind);
    let badge_style = format!("--chip:{}", meta.color);
    let glyph = glyph_of(meta.glyph, CHIP_STROKE, "size-2.5");
    rsx! {
        span { class: "relative inline-flex shrink-0",
            PersonAvatar { person }
            span {
                aria_hidden: "true",
                class: "bg-card absolute -end-1 -bottom-1 inline-flex rounded-full p-px",
                span {
                    style: badge_style,
                    class: "chip-3d inline-flex size-4 items-center justify-center rounded-full",
                    {glyph}
                }
            }
        }
    }
}

/// Where a task stands, as a coloured chip with its glyph and its name.
#[component]
pub fn StatusChip(status: StatusId) -> Element {
    let meta = status_meta_of(status);
    let chip_style = format!("--chip:{}", meta.color);
    let glyph = glyph_of(meta.glyph, CHIP_STROKE, "size-3");
    rsx! {
        span {
            style: chip_style,
            class: "chip-3d inline-flex h-5 items-center gap-1 rounded-md px-1.5 text-xs font-medium whitespace-nowrap",
            {glyph}
            "{meta.label}"
        }
    }
}
