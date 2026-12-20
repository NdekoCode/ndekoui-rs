//! The integrations of ndekoui's Orbiting Circles page, as
//! `app/docs/orbiting-circles/orbiting-circles-integrations.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CalendarIcon, CloudIcon, CodeIcon, DatabaseIcon, FileTextIcon, Icon, IconProps, LayersIcon,
    MailIcon, MessageCircleIcon, ServerIcon,
};

use crate::components::core::orbiting_circles::OrbitingCircles;

const INNER: [Icon; 3] = [MailIcon, CalendarIcon, DatabaseIcon];

const OUTER: [Icon; 5] = [
    CloudIcon,
    CodeIcon,
    FileTextIcon,
    MessageCircleIcon,
    ServerIcon,
];

fn tile_of(icon: Icon) -> Element {
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    let icon = icon(icon_props);

    rsx! {
        span { class: "bg-muted text-muted-foreground flex size-full items-center justify-center rounded-lg",
            {icon}
        }
    }
}

#[component]
pub fn OrbitingCirclesIntegrations() -> Element {
    let inner = INNER.map(tile_of).into_iter().collect::<Vec<_>>();
    let outer = OUTER.map(tile_of).into_iter().collect::<Vec<_>>();

    rsx! {
        div {
            role: "img",
            "aria-label": "Eight sources orbiting one workspace",
            class: "relative h-[380px] w-full max-w-md overflow-hidden",
            span { class: "gem-plate absolute top-1/2 left-1/2 flex size-14 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-2xl [--gem:var(--primary)]",
                LayersIcon { class: "size-6" }
            }
            OrbitingCircles { items: inner, radius: 78.0, duration: 22.0, icon_size: 36.0 }
            OrbitingCircles {
                items: outer,
                radius: 150.0,
                duration: 36.0,
                icon_size: 36.0,
                reverse: true,
                start_angle: -60.0,
            }
        }
    }
}
