//! The cities and routes of ndekoui's Globe page, as
//! `app/docs/globe/globe-cities.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};

const KINSHASA: GlobeLocation = (-4.44, 15.27);

const LAGOS: GlobeLocation = (6.52, 3.38);

const LISBON: GlobeLocation = (38.72, -9.14);

const MONTREAL: GlobeLocation = (45.5, -73.57);

const NAIROBI: GlobeLocation = (-1.29, 36.82);

const SINGAPORE: GlobeLocation = (1.35, 103.82);

fn city(name: &str, location: GlobeLocation) -> GlobeMarker {
    GlobeMarker {
        location,
        size: None,
        label: Some(name.to_string()),
    }
}

fn cities() -> Vec<GlobeMarker> {
    let home = GlobeMarker {
        size: Some(0.07),
        ..city("Kinshasa", KINSHASA)
    };
    vec![
        home,
        city("Lagos", LAGOS),
        city("Lisbon", LISBON),
        city("Montreal", MONTREAL),
        city("Nairobi", NAIROBI),
        city("Singapore", SINGAPORE),
    ]
}

fn routes() -> Vec<GlobeArc> {
    vec![
        GlobeArc {
            from: KINSHASA,
            to: LISBON,
        },
        GlobeArc {
            from: KINSHASA,
            to: NAIROBI,
        },
        GlobeArc {
            from: LISBON,
            to: MONTREAL,
        },
    ]
}

#[component]
pub fn GlobeCities() -> impl IntoView {
    view! {
        <div class="flex w-full flex-col items-center gap-2 py-6">
            <Globe
                markers=cities()
                arcs=routes()
                label="Globe showing the six cities of a fictional team"
                class="max-w-[420px]"
            />
            <p class="text-muted-foreground text-xs">
                "Illustrative: the cities of a fictional team"
            </p>
        </div>
    }
}
