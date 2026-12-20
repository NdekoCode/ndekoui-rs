//! A walk whose card tilts toward the pointer.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::CompassIcon;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

#[component]
pub fn HoverCardsTilt() -> Element {
    let image = HoverEffectCardImage {
        src: "/images/scenes/scene-07.svg".to_string(),
        alt: "Flat illustration of dark hills under the moon at night".to_string(),
    };
    let meta = rsx! {
        CompassIcon { class: "size-3.5" }
        span { "Starts at the north car park" }
    };

    rsx! {
        HoverEffectCard {
            effect: HoverEffect::Tilt,
            href: "#",
            class: "w-full max-w-72",
            title: "Night walk on the Calder ridge",
            description: "A guided route of 11 km with a stop at the old lookout",
            image,
            meta,
        }
    }
}
