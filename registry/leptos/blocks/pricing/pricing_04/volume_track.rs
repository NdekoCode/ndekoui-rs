use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::slider::Slider;

use super::data::Plan;
use super::volume_model::{
    LAST_POSITION, Zone, format_volume, notches, position_of, share_of, volume_at, zones,
};

const ZONE_INK: &str = "text-muted-foreground transition-colors duration-200 data-current:text-foreground data-current:font-medium";

const ZONE_NAME: &str = "absolute top-0 left-0 -translate-x-1/2 text-xs whitespace-nowrap";

/// A zero-width anchor moved by a share of the row: it never widens the
/// page.
fn anchor_style_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("transform:translateX({percent}cqw)")
}

fn zone_center_of(zone: &Zone) -> f64 {
    let sum = zone.from + zone.to;
    let middle = sum / 2.0;
    share_of(middle)
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("");
    }
    None
}

/// Notches drawn across the track where another plan becomes the cheapest;
/// the track paints over their middle.
#[component]
fn TrackNotches() -> impl IntoView {
    let marks = notches()
        .iter()
        .map(|notch| {
            let share = share_of(notch.position);
            let style = anchor_style_of(share);
            view! {
                <span style=style class="absolute inset-y-0 left-0 w-0">
                    <span class="bg-foreground/35 absolute inset-y-0 left-0 w-px -translate-x-1/2" />
                </span>
            }
        })
        .collect_view();
    view! {
        <div
            aria-hidden="true"
            class="@container pointer-events-none absolute inset-x-0 top-1/2 h-3 -translate-y-1/2"
        >
            {marks}
        </div>
    }
}

#[component]
fn ZoneNames(cheapest: Signal<&'static Plan>) -> impl IntoView {
    let names = zones()
        .iter()
        .map(|zone| {
            let center = zone_center_of(zone);
            let style = anchor_style_of(center);
            let plan = zone.plan;
            let current = move || {
                let is_current = cheapest.get().id == plan.id;
                current_of(is_current)
            };
            let class = cn(&[ZONE_NAME, ZONE_INK]);
            view! {
                <span style=style class="absolute top-0 left-0 w-0">
                    <span data-current=current class=class>
                        {plan.name}
                    </span>
                </span>
            }
        })
        .collect_view();
    view! {
        <div aria-hidden="true" class="@container relative h-5">
            {names}
        </div>
    }
}

/// The same volume on a log track, with a notch wherever the cheapest plan
/// changes and the plan named on each stretch.
#[component]
pub fn VolumeTrack(
    #[prop(into)] volume: Signal<f64>,
    #[prop(into)] cheapest: Signal<&'static Plan>,
    on_volume_change: Callback<f64>,
) -> impl IntoView {
    let position = Signal::derive(move || {
        let current = position_of(volume.get());
        vec![current]
    });
    let last_position = LAST_POSITION as f64;
    let change = Callback::new(move |values: Vec<f64>| {
        let Some(next_position) = values.first().copied() else {
            return;
        };
        let next = volume_at(next_position);
        on_volume_change.run(next);
    });
    let spoken_value = Callback::new(move |_: (String, f64, usize)| {
        let spoken_volume = format_volume(volume.get());
        let name = cheapest.get().name;
        format!("{spoken_volume} requests a month, {name} is the cheapest")
    });
    view! {
        <div class="flex flex-col gap-1.5">
            <div class="relative">
                <TrackNotches />
                <Slider
                    value=position
                    min=0.0
                    max=last_position
                    step=1.0
                    thumb_labels=vec!["Requests a month".to_string()]
                    get_aria_value_text=spoken_value
                    on_value_change=change
                />
            </div>
            <ZoneNames cheapest=cheapest />
        </div>
    }
}
