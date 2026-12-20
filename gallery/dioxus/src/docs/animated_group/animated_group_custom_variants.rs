//! The rising gallery of ndekoui's Animated Group page, as
//! `app/docs/animated-group/animated-group-custom-variants.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CompassIcon, FeatherIcon, Icon, IconProps, MoonIcon, SunIcon};
use ndekoui_dioxus::motion::Transition;

use crate::components::core::animated_group::{
    AnimatedGroup, AnimatedGroupLook, AnimatedGroupVariant, AnimatedGroupVariants,
};

/// The group keeps its own fade, which these variants repeat.
const RISE: AnimatedGroupVariants = AnimatedGroupVariants {
    container: None,
    item: Some(AnimatedGroupVariant {
        hidden: AnimatedGroupLook {
            opacity: Some(0.0),
            y: Some(40.0),
            blur: Some(4.0),
            ..AnimatedGroupLook::NONE
        },
        visible: AnimatedGroupLook {
            opacity: Some(1.0),
            y: Some(0.0),
            blur: Some(0.0),
            ..AnimatedGroupLook::NONE
        },
        transition: Some(Transition::spring(1.2, 0.3)),
    }),
    stagger_children: Some(0.05),
};

struct Artwork {
    title: &'static str,
    meta: &'static str,
    icon: Icon,
    tile: &'static str,
    gem: &'static str,
}

const ARTWORKS: [Artwork; 4] = [
    Artwork {
        title: "Morning tide",
        meta: "Oil on linen",
        icon: SunIcon,
        tile: "bg-warning/10",
        gem: "[--gem:var(--warning)]",
    },
    Artwork {
        title: "Orchard in May",
        meta: "Gouache",
        icon: FeatherIcon,
        tile: "bg-success/10",
        gem: "[--gem:var(--success)]",
    },
    Artwork {
        title: "Harbour lights",
        meta: "Ink on paper",
        icon: MoonIcon,
        tile: "bg-info/10",
        gem: "[--gem:var(--info)]",
    },
    Artwork {
        title: "Quiet street",
        meta: "Charcoal",
        icon: CompassIcon,
        tile: "bg-foreground/[0.04]",
        gem: "[--gem:var(--muted-foreground)]",
    },
];

const TILE: &str = "flex aspect-[4/5] w-full flex-col justify-between rounded-lg p-3";

const PLATE: &str = "gem-plate grid size-8 place-items-center rounded-md";

fn artwork_tile(artwork: &Artwork) -> Element {
    let glyph = (artwork.icon)(IconProps {
        class: Some("size-4".to_string()),
        ..IconProps::default()
    });
    rsx! {
        div { class: cn(&[TILE, artwork.tile]),
            span { class: cn(&[PLATE, artwork.gem]), {glyph} }
            span { class: "flex flex-col",
                span { class: "text-foreground text-[13px] font-medium", {artwork.title} }
                span { class: "text-muted-foreground text-xs", {artwork.meta} }
            }
        }
    }
}

#[component]
pub fn AnimatedGroupCustomVariants() -> Element {
    let artworks: Vec<Element> = ARTWORKS.iter().map(artwork_tile).collect();
    rsx! {
        AnimatedGroup {
            class: "grid grid-cols-2 gap-4 p-8 md:grid-cols-3 lg:grid-cols-4",
            variants: RISE,
            items: artworks,
        }
    }
}
