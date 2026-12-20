//! The chosen city of ndekoui's Globe page, as
//! `app/docs/globe/globe-focus.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::globe::{Globe, GlobeLocation, GlobeMarker};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const CITIES: [(&str, GlobeLocation); 4] = [
    ("Kinshasa", (-4.44, 15.27)),
    ("Montreal", (45.5, -73.57)),
    ("Singapore", (1.35, 103.82)),
    ("São Paulo", (-23.55, -46.63)),
];

fn marker_of((name, location): (&str, GlobeLocation)) -> GlobeMarker {
    GlobeMarker {
        location,
        size: None,
        label: Some(name.to_string()),
    }
}

/// Where the chosen city is, or nothing while none is chosen.
fn location_of(chosen: &[String]) -> Option<GlobeLocation> {
    let chosen_name = chosen.first()?;
    let city = CITIES.iter().find(|(name, _)| name == chosen_name);
    city.map(|(_, location)| *location)
}

#[component]
pub fn GlobeFocus() -> impl IntoView {
    let chosen = RwSignal::new(vec![CITIES[0].0.to_string()]);
    let pressed = Signal::derive(move || Some(chosen.get()));
    let focus = Signal::derive(move || chosen.with(|chosen| location_of(chosen)));
    let choose = move |next: Vec<String>| chosen.set(next);
    let markers = CITIES.map(marker_of);
    let options = move || {
        let items = CITIES
            .iter()
            .map(|(name, _)| view! { <ToggleGroupItem value=*name>{*name}</ToggleGroupItem> });
        items.collect_view()
    };

    view! {
        <div class="flex w-full flex-col items-center gap-4 py-6">
            <ToggleGroup
                variant=ToggleVariant::Outline
                size=ToggleSize::Sm
                value=pressed
                on_value_change=choose
                attr:aria-label="City to show"
            >
                {options}
            </ToggleGroup>
            <Globe
                markers=markers.to_vec()
                focus=focus
                label="Globe turning to the chosen city"
                class="max-w-[380px]"
            />
            <p class="text-muted-foreground text-xs">
                "Press the chosen city again to let the globe turn on its own"
            </p>
        </div>
    }
}
