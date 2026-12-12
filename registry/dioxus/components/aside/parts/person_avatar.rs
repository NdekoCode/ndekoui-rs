use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ClockIcon, MinusIcon, MoonIcon};

use crate::components::ui::avatar::Avatar;

use super::people::{Person, Presence};

const BADGE_STROKE: f64 = 2.75;

/// How a presence reads and looks on an avatar.
struct PresenceMeta {
    label: &'static str,
    color: &'static str,
    glyph: fn() -> Element,
}

fn clock_glyph() -> Element {
    rsx! {
        ClockIcon { stroke_width: BADGE_STROKE }
    }
}

fn check_glyph() -> Element {
    rsx! {
        CheckIcon { stroke_width: BADGE_STROKE }
    }
}

fn moon_glyph() -> Element {
    rsx! {
        MoonIcon { stroke_width: BADGE_STROKE }
    }
}

fn minus_glyph() -> Element {
    rsx! {
        MinusIcon { stroke_width: BADGE_STROKE }
    }
}

fn presence_meta_of(presence: Presence) -> PresenceMeta {
    match presence {
        Presence::Tracking => PresenceMeta {
            label: "Tracking time",
            color: "var(--primary)",
            glyph: clock_glyph,
        },
        Presence::Online => PresenceMeta {
            label: "Online",
            color: "var(--success)",
            glyph: check_glyph,
        },
        Presence::Away => PresenceMeta {
            label: "Away",
            color: "var(--warning)",
            glyph: moon_glyph,
        },
        Presence::Offline => PresenceMeta {
            label: "Offline",
            color: "var(--muted-foreground)",
            glyph: minus_glyph,
        },
    }
}

/// The size of a person's avatar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

fn avatar_size_of(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Xs => "size-5",
        AvatarSize::Sm => "size-6",
        AvatarSize::Md => "size-8",
        AvatarSize::Lg => "size-12",
    }
}

fn badge_size_of(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Xs => "size-2.5 [&_svg]:size-1.5",
        AvatarSize::Sm => "size-3 [&_svg]:size-2",
        AvatarSize::Md => "size-3.5 [&_svg]:size-2",
        AvatarSize::Lg => "size-4.5 [&_svg]:size-3",
    }
}

const SLOT: &str = "relative inline-flex shrink-0";

const BADGE_RING: &str = "absolute -right-0.5 -bottom-0.5 flex rounded-full bg-[var(--aside-surface,var(--popover))] p-px";

const BADGE: &str = "chip-3d flex items-center justify-center rounded-full";

/// A person's avatar, with their presence as a small glyph when given.
#[component]
pub fn PersonAvatar(
    person: Person,
    #[props(default)] size: AvatarSize,
    /// Drawn as a small glyph on the avatar, never as a plain dot; its
    /// label is read by screen readers.
    presence: Option<Presence>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SLOT, &caller_classes]);
    rsx! {
        span { class: classes,
            Avatar { class: avatar_size_of(size), seed: person.name }
            if let Some(shown) = presence {
                PresenceGlyph { presence: shown, size }
            }
        }
    }
}

#[component]
fn PresenceGlyph(presence: Presence, size: AvatarSize) -> Element {
    let meta = presence_meta_of(presence);
    let badge_style = format!("--chip:{}", meta.color);
    let badge_class = cn(&[BADGE, badge_size_of(size)]);
    rsx! {
        span { class: BADGE_RING,
            span { style: badge_style, class: badge_class, {(meta.glyph)()} }
        }
        span { class: "sr-only", "{meta.label}" }
    }
}
