//! The offices of ndekoui's Dotted map page, as
//! `app/docs/dotted-map/dotted-map-offices.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::dotted_map::{DottedMap, DottedMapMarker};

fn office(name: &str, lat: f64, lng: f64) -> DottedMapMarker {
    DottedMapMarker {
        lat,
        lng,
        label: Some(name.to_string()),
        pulse: None,
    }
}

fn offices() -> Vec<DottedMapMarker> {
    vec![
        office("Kinshasa", -4.44, 15.27),
        office("Lisbon", 38.72, -9.14),
        office("Montreal", 45.5, -73.57),
        office("Nairobi", -1.29, 36.82),
        office("Singapore", 1.35, 103.82),
    ]
}

#[component]
pub fn DottedMapOffices() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-2xl flex-col gap-3 px-4 py-10">
            <DottedMap
                markers=offices()
                pulse=true
                label="World map with the five offices of a fictional company"
            />
            <p class="text-muted-foreground text-center text-xs">
                "Illustrative: the offices of a fictional company"
            </p>
        </div>
    }
}
