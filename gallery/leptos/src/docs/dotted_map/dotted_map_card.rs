//! The card of ndekoui's Dotted map page, as
//! `app/docs/dotted-map/dotted-map-card.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::dotted_map::{DottedMap, DottedMapMarker};

const SESSIONS: [DottedMapMarker; 6] = [
    DottedMapMarker {
        lat: 48.86,
        lng: 2.35,
        label: None,
        pulse: Some(true),
    },
    DottedMapMarker {
        lat: 6.52,
        lng: 3.38,
        label: None,
        pulse: None,
    },
    DottedMapMarker {
        lat: -23.55,
        lng: -46.63,
        label: None,
        pulse: None,
    },
    DottedMapMarker {
        lat: 19.08,
        lng: 72.88,
        label: None,
        pulse: Some(true),
    },
    DottedMapMarker {
        lat: 35.68,
        lng: 139.69,
        label: None,
        pulse: None,
    },
    DottedMapMarker {
        lat: 40.71,
        lng: -74.01,
        label: None,
        pulse: None,
    },
];

#[component]
pub fn DottedMapCard() -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border w-full max-w-md rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">"Open sessions"</h3>
                <span class="text-muted-foreground text-xs">"Illustrative"</span>
            </div>
            <p class="text-muted-foreground mt-0.5 text-xs">
                "Six cities, two of them active in the last minute"
            </p>
            <DottedMap
                markers=SESSIONS.to_vec()
                dot_size=0.45
                class="mt-4"
                dot_class="text-foreground/15"
                label="World map with six open sessions, two of them active"
            />
        </div>
    }
}
