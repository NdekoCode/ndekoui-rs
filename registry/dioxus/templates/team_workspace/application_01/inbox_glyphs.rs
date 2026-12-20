use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{AtSignIcon, CircleDashedIcon, MessageCircleIcon, UserIcon};

use crate::components::ui::avatar::Avatar;

use super::data::{NotificationKind, Person};

const BADGE_STROKE: f64 = 2.25;

const BADGE: &str = "inline-flex size-4 items-center justify-center rounded-full";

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
