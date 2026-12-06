use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    AtSignIcon, CircleDashedIcon, MailIcon, MessageCircleIcon, UserRoundPlusIcon,
};

use crate::components::ui::avatar::Avatar;

use super::people::Person;

const GLYPH_STROKE: f64 = 2.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    Mention,
    Comment,
    Assigned,
    Status,
    Invite,
}

/// How a kind of notification shows: its name, its colour and its glyph,
/// drawn with the classes it is given.
#[derive(Clone, Copy)]
pub struct KindMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub glyph: fn(&'static str) -> Element,
}

fn mention_glyph(class: &'static str) -> Element {
    rsx! {
        AtSignIcon { stroke_width: GLYPH_STROKE, class }
    }
}

fn comment_glyph(class: &'static str) -> Element {
    rsx! {
        MessageCircleIcon { stroke_width: GLYPH_STROKE, class }
    }
}

fn assigned_glyph(class: &'static str) -> Element {
    rsx! {
        UserRoundPlusIcon { stroke_width: GLYPH_STROKE, class }
    }
}

fn status_glyph(class: &'static str) -> Element {
    rsx! {
        CircleDashedIcon { stroke_width: GLYPH_STROKE, class }
    }
}

fn invite_glyph(class: &'static str) -> Element {
    rsx! {
        MailIcon { stroke_width: GLYPH_STROKE, class }
    }
}

pub fn kind_meta_of(kind: NotificationKind) -> KindMeta {
    match kind {
        NotificationKind::Mention => KindMeta {
            label: "Mention",
            color: "var(--info)",
            glyph: mention_glyph,
        },
        NotificationKind::Comment => KindMeta {
            label: "Comment",
            color: "var(--success)",
            glyph: comment_glyph,
        },
        NotificationKind::Assigned => KindMeta {
            label: "Assignment",
            color: "var(--primary)",
            glyph: assigned_glyph,
        },
        NotificationKind::Status => KindMeta {
            label: "Status change",
            color: "var(--muted-foreground)",
            glyph: status_glyph,
        },
        NotificationKind::Invite => KindMeta {
            label: "Invitation",
            color: "var(--warning)",
            glyph: invite_glyph,
        },
    }
}

/// A sender's face with the kind of the notification on its lower corner.
#[component]
pub fn SenderAvatar(
    person: Person,
    kind: NotificationKind,
    /// The colour behind the badge's cut-out: the surface the avatar sits on.
    #[props(into, default = "bg-card".to_string())]
    surface_class: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let meta = kind_meta_of(kind);
    let badge_style = format!("--chip:{}", meta.color);
    let surface_classes = cn(&[
        "absolute -end-1 -bottom-1 inline-flex rounded-full p-px",
        &surface_class,
    ]);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative inline-flex shrink-0", &caller_classes]);
    rsx! {
        span { class: classes,
            Avatar { class: "size-8", seed: person.name }
            span { aria_hidden: "true", class: surface_classes,
                span {
                    style: badge_style,
                    class: "chip-3d inline-flex size-4 items-center justify-center rounded-full",
                    {(meta.glyph)("size-2.5")}
                }
            }
        }
    }
}
