use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::motion_dotted_map::dotted_map_points::{
    DOTTED_MAP_BOUNDS, DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};

/// A place on the map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DottedMapMarker {
    /// The latitude, in degrees.
    pub lat: f64,
    /// The longitude, in degrees.
    pub lng: f64,
    /// The name shown above the marker.
    pub label: Option<String>,
    /// Whether the marker pulses. The map's own `pulse` when left out.
    pub pulse: Option<bool>,
}

/// A marker with its place on the grid.
#[derive(Clone, PartialEq)]
struct PlacedMarker {
    marker: DottedMapMarker,
    x: f64,
    y: f64,
}

/// The half dot of room kept around the grid, so the dots on its edge are
/// whole.
const EDGE: f64 = 0.5;

const VIEW_WIDTH: f64 = DOTTED_MAP_WIDTH + EDGE * 2.0;

const VIEW_HEIGHT: f64 = DOTTED_MAP_HEIGHT + EDGE * 2.0;

const DEFAULT_DOT_SIZE: f64 = 0.5;

const DEFAULT_MARKER_SIZE: f64 = 1.1;

const LONGITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lng_max - DOTTED_MAP_BOUNDS.lng_min;

const LATITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lat_max - DOTTED_MAP_BOUNDS.lat_min;

/// Each marker pulses a little after the one before it.
const PULSE_STAGGER_MS: usize = 450;

const PULSE_CLASS: &str =
    "origin-center animate-ping [transform-box:fill-box] motion-reduce:hidden";

const LABEL_CLASS: &str = "bg-popover text-popover-foreground hairline-ring ring-border pointer-events-none absolute -mt-2 -translate-x-1/2 -translate-y-full rounded-md px-1.5 py-0.5 text-[11px] leading-4 font-medium whitespace-nowrap shadow-[0_1px_2px_rgb(0_0_0/0.06)]";

fn percent_of(value: f64, span: f64) -> f64 {
    let share = (value + EDGE) / span;
    share * 100.0
}

fn placed(marker: DottedMapMarker) -> PlacedMarker {
    let from_west = marker.lng - DOTTED_MAP_BOUNDS.lng_min;
    let from_north = DOTTED_MAP_BOUNDS.lat_max - marker.lat;
    let across = from_west / LONGITUDE_SPAN;
    let down = from_north / LATITUDE_SPAN;
    PlacedMarker {
        marker,
        x: across * DOTTED_MAP_WIDTH,
        y: down * DOTTED_MAP_HEIGHT,
    }
}

fn label_style_of(placed: &PlacedMarker) -> String {
    let left = percent_of(placed.x, VIEW_WIDTH);
    let top = percent_of(placed.y, VIEW_HEIGHT);
    format!("left:{left}%;top:{top}%")
}

fn pulse_style_of(index: usize) -> String {
    let delay = index * PULSE_STAGGER_MS;
    format!("animation-duration:2.4s;animation-delay:{delay}ms")
}

fn view_box_of() -> String {
    let start = -EDGE;
    format!("{start} {start} {VIEW_WIDTH} {VIEW_HEIGHT}")
}

/// A world map drawn in dots from a pre-generated grid: one path whose
/// round-capped dashes put a dot on every grid unit of land. Its markers
/// can pulse and carry a name.
#[component]
pub fn DottedMap(
    /// The places marked on the map.
    #[props(default)]
    markers: Vec<DottedMapMarker>,
    /// Whether the markers pulse, unless they say otherwise.
    #[props(default)]
    pulse: bool,
    /// The width of each dot, in grid units.
    #[props(default = DEFAULT_DOT_SIZE)]
    dot_size: f64,
    /// The width of each marker, in grid units.
    #[props(default = DEFAULT_MARKER_SIZE)]
    marker_size: f64,
    #[props(into)] class: Option<String>,
    /// Classes of the dots, such as their colour.
    #[props(into)]
    dot_class: Option<String>,
    /// What screen readers say of the map.
    #[props(into, default = "World map".to_string())]
    label: String,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative w-full", &caller_class]);
    let caller_dot_class = dot_class.unwrap_or_default();
    let dots_class = cn(&["text-foreground/20", &caller_dot_class]);
    let marker_radius = marker_size / 2.0;
    let placed_markers: Vec<PlacedMarker> = markers.into_iter().map(placed).collect();
    rsx! {
        div { class: root_class,
            svg {
                "viewBox": view_box_of(),
                "role": "img",
                "aria-label": label,
                class: "block h-auto w-full",
                path {
                    "d": DOTTED_MAP_PATH,
                    "fill": "none",
                    "stroke": "currentColor",
                    "stroke-width": "{dot_size}",
                    "stroke-linecap": "round",
                    "stroke-dasharray": "0 1",
                    class: dots_class,
                }
                for (index , placed) in placed_markers.iter().enumerate() {
                    MarkerDisc {
                        key: "{index}",
                        x: placed.x,
                        y: placed.y,
                        index,
                        radius: marker_radius,
                        is_pulsing: placed.marker.pulse.unwrap_or(pulse),
                    }
                }
            }
            for (index , placed) in placed_markers.iter().enumerate() {
                if let Some(label) = &placed.marker.label {
                    span {
                        key: "{index}",
                        style: label_style_of(placed),
                        class: LABEL_CLASS,
                        "{label}"
                    }
                }
            }
        }
    }
}

/// The disc of a marker, over the one that pulses.
#[component]
fn MarkerDisc(x: f64, y: f64, index: usize, radius: f64, is_pulsing: bool) -> Element {
    rsx! {
        g { class: "text-primary",
            if is_pulsing {
                circle {
                    "cx": "{x}",
                    "cy": "{y}",
                    "r": "{radius}",
                    "fill": "currentColor",
                    "opacity": "0.45",
                    "aria-hidden": "true",
                    style: pulse_style_of(index),
                    class: PULSE_CLASS,
                }
            }
            circle {
                "cx": "{x}",
                "cy": "{y}",
                "r": "{radius}",
                "fill": "currentColor",
            }
        }
    }
}

/// A file of this component alone.
pub mod dotted_map_points;
