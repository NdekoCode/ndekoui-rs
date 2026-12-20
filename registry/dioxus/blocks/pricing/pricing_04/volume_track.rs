use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::slider::Slider;

use super::data::Plan;
use super::volume_model::{
    LAST_POSITION, Notch, Zone, format_volume, notches, position_of, share_of, volume_at, zones,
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

fn notch_style_of(notch: &Notch) -> String {
    let share = share_of(notch.position);
    anchor_style_of(share)
}

fn zone_style_of(zone: &Zone) -> String {
    let center = zone_center_of(zone);
    anchor_style_of(center)
}

fn current_of(zone: &Zone, cheapest: &Plan) -> Option<&'static str> {
    let is_current = zone.plan.id == cheapest.id;
    if is_current {
        return Some("");
    }
    None
}

/// Notches drawn across the track where another plan becomes the cheapest;
/// the track paints over their middle.
#[component]
fn TrackNotches() -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            class: "@container pointer-events-none absolute inset-x-0 top-1/2 h-3 -translate-y-1/2",
            for notch in notches() {
                span {
                    key: "{notch.volume}",
                    style: notch_style_of(notch),
                    class: "absolute inset-y-0 left-0 w-0",
                    span { class: "bg-foreground/35 absolute inset-y-0 left-0 w-px -translate-x-1/2" }
                }
            }
        }
    }
}

#[component]
fn ZoneNames(cheapest: &'static Plan) -> Element {
    let class = cn(&[ZONE_NAME, ZONE_INK]);
    rsx! {
        div { aria_hidden: "true", class: "@container relative h-5",
            for zone in zones() {
                span {
                    key: "{zone.from}",
                    style: zone_style_of(zone),
                    class: "absolute top-0 left-0 w-0",
                    span {
                        "data-current": current_of(zone, cheapest),
                        class: class.clone(),
                        "{zone.plan.name}"
                    }
                }
            }
        }
    }
}

/// The same volume on a log track, with a notch wherever the cheapest plan
/// changes and the plan named on each stretch.
#[component]
pub fn VolumeTrack(
    volume: f64,
    cheapest: &'static Plan,
    on_volume_change: EventHandler<f64>,
) -> Element {
    let position = position_of(volume);
    let last_position = LAST_POSITION as f64;
    let spoken_value = use_callback(move |_: (String, f64, usize)| {
        let spoken_volume = format_volume(volume);
        let name = cheapest.name;
        format!("{spoken_volume} requests a month, {name} is the cheapest")
    });
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { class: "relative",
                TrackNotches {}
                Slider {
                    value: vec![position],
                    min: 0.0,
                    max: last_position,
                    step: 1.0,
                    thumb_labels: vec!["Requests a month".to_string()],
                    get_aria_value_text: spoken_value,
                    on_value_change: move |values: Vec<f64>| {
                        let Some(next_position) = values.first().copied() else {
                            return;
                        };
                        let next = volume_at(next_position);
                        on_volume_change.call(next);
                    },
                }
            }
            ZoneNames { cheapest }
        }
    }
}
