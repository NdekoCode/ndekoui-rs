//! A member's face with their presence on its corner.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::IconProps;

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
    #[prop(optional)] size: PresenceSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let presence = presence_meta_of(member.presence);
    let badge_style = format!("--chip:{}", presence.color);
    let sizes = sizes_of(size);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["relative inline-flex shrink-0", &caller_classes])
    };
    let badge_class = cn(&[
        "chip-3d flex items-center justify-center rounded-full",
        sizes.badge,
    ]);
    let glyph_props = IconProps::builder()
        .class(sizes.glyph)
        .stroke_width(GLYPH_STROKE)
        .build();
    let glyph = (presence.glyph)(glyph_props);
    view! {
        <span class=classes>
            <Avatar class=sizes.avatar seed=member.name />
            <span
                aria-hidden="true"
                class="absolute -end-0.5 -bottom-0.5 flex rounded-full p-px bg-card"
            >
                <span style=badge_style class=badge_class>
                    {glyph}
                </span>
            </span>
            <span class="sr-only">{presence.label}</span>
        </span>
    }
}
