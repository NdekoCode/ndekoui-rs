use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ClockIcon, MailIcon, MinusIcon, MoonIcon};

use crate::components::ui::avatar::Avatar;

use super::people::{Person, Presence};

const BADGE_STROKE: f64 = 2.75;

/// How a presence reads and looks on an avatar.
struct PresenceMeta {
    label: &'static str,
    color: &'static str,
    glyph: fn() -> AnyView,
}

fn clock_glyph() -> AnyView {
    view! { <ClockIcon stroke_width=BADGE_STROKE /> }.into_any()
}

fn check_glyph() -> AnyView {
    view! { <CheckIcon stroke_width=BADGE_STROKE /> }.into_any()
}

fn moon_glyph() -> AnyView {
    view! { <MoonIcon stroke_width=BADGE_STROKE /> }.into_any()
}

fn minus_glyph() -> AnyView {
    view! { <MinusIcon stroke_width=BADGE_STROKE /> }.into_any()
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
    Sm,
    #[default]
    Md,
    Lg,
}

fn avatar_size_of(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Sm => "size-6",
        AvatarSize::Md => "size-8",
        AvatarSize::Lg => "size-10",
    }
}

fn badge_size_of(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Sm => "size-3 [&_svg]:size-2",
        AvatarSize::Md => "size-3.5 [&_svg]:size-2",
        AvatarSize::Lg => "size-4 [&_svg]:size-2.5",
    }
}

const SLOT: &str = "relative inline-flex shrink-0";

const BADGE_RING: &str = "bg-popover absolute -right-0.5 -bottom-0.5 flex rounded-full p-px";

const BADGE: &str = "chip-3d flex items-center justify-center rounded-full";

const PENDING: &str = "hairline-border border-foreground/25 text-muted-foreground flex items-center justify-center rounded-full border-dashed";

#[component]
pub fn PersonAvatar(
    person: Person,
    #[prop(optional)] size: AvatarSize,
    /// Drawn as a small glyph on the avatar; its label is read by screen
    /// readers.
    #[prop(optional)]
    presence: Option<Presence>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SLOT, &caller_classes])
    };
    let badge = presence.map(|shown| view! { <PresenceBadge presence=shown size=size /> });
    view! {
        <span class=classes>
            <Avatar class=avatar_size_of(size) seed=person.name />
            {badge}
        </span>
    }
}

#[component]
fn PresenceBadge(presence: Presence, size: AvatarSize) -> impl IntoView {
    let meta = presence_meta_of(presence);
    let badge_style = format!("--chip:{}", meta.color);
    let badge_class = cn(&[BADGE, badge_size_of(size)]);
    view! {
        <span class=BADGE_RING>
            <span style=badge_style class=badge_class>
                {(meta.glyph)()}
            </span>
        </span>
        <span class="sr-only">{meta.label}</span>
    }
}

/// Someone invited who has not joined yet: an empty dashed slot with an
/// envelope and a clock.
#[component]
pub fn PendingAvatar(
    #[prop(optional)] size: AvatarSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SLOT, &caller_classes])
    };
    let slot_class = cn(&[PENDING, avatar_size_of(size)]);
    let badge_class = cn(&[BADGE, badge_size_of(size)]);
    view! {
        <span aria-hidden="true" class=classes>
            <span class=slot_class>
                <MailIcon class="size-[45%]" />
            </span>
            <span class=BADGE_RING>
                <span style="--chip:var(--warning)" class=badge_class>
                    <ClockIcon stroke_width=BADGE_STROKE />
                </span>
            </span>
        </span>
    }
}
