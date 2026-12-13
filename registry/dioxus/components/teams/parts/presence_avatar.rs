//! A member's face with their presence on its corner.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::IconProps;

use crate::components::ui::avatar::Avatar;

use super::people::{Member, presence_meta_of};

const GLYPH_STROKE: f64 = 2.75;

/// The size of a presence avatar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PresenceSize {
    Sm,
    #[default]
    Md,
    Lg,
}

struct Sizes {
    avatar: &'static str,
    badge: &'static str,
    glyph: &'static str,
}

fn sizes_of(size: PresenceSize) -> Sizes {
    match size {
        PresenceSize::Sm => Sizes {
            avatar: "size-7",
            badge: "size-3.5",
            glyph: "size-2",
        },
        PresenceSize::Md => Sizes {
            avatar: "size-9",
            badge: "size-4",
            glyph: "size-2.5",
        },
        PresenceSize::Lg => Sizes {
            avatar: "size-12",
            badge: "size-5",
            glyph: "size-3",
        },
    }
}

/// A person's face with their presence as a small glyph on its corner,
/// read out after the name.
#[component]
pub fn PresenceAvatar(
    member: Member,
    #[props(default)] size: PresenceSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let presence = presence_meta_of(member.presence);
    let badge_style = format!("--chip:{}", presence.color);
    let sizes = sizes_of(size);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative inline-flex shrink-0", &caller_classes]);
    let badge_class = cn(&[
        "chip-3d flex items-center justify-center rounded-full",
        sizes.badge,
    ]);
    let glyph_props = IconProps {
        class: Some(sizes.glyph.to_string()),
        stroke_width: Some(GLYPH_STROKE),
        ..IconProps::default()
    };
    rsx! {
        span { class: classes,
            Avatar { class: sizes.avatar, seed: member.name }
            span {
                aria_hidden: "true",
                class: "absolute -end-0.5 -bottom-0.5 flex rounded-full p-px bg-card",
                span { style: badge_style, class: badge_class, {(presence.glyph)(glyph_props)} }
            }
            span { class: "sr-only", "{presence.label}" }
        }
    }
}
