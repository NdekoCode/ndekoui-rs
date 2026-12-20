//! A walk whose card tilts toward the pointer.

use leptos::prelude::*;
use ndekoui_leptos::icons::CompassIcon;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

#[component]
pub fn HoverCardsTilt() -> impl IntoView {
    let image = HoverEffectCardImage {
        src: "/images/scenes/scene-07.svg".to_string(),
        alt: "Flat illustration of dark hills under the moon at night".to_string(),
    };
    let meta = || {
        view! {
            <CompassIcon class="size-3.5" />
            <span>"Starts at the north car park"</span>
        }
    };

    view! {
        <HoverEffectCard
            effect=HoverEffect::Tilt
            href="#"
            class="w-full max-w-72"
            title="Night walk on the Calder ridge"
            description="A guided route of 11 km with a stop at the old lookout"
            image=image
            meta=meta
        />
    }
}
