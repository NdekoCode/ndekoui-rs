use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::dotted_map_points::{
    DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};

/// The half dot of room kept around the grid, so the dots on its edge are
/// whole.
const EDGE: f64 = 0.5;

const VIEW_WIDTH: f64 = DOTTED_MAP_WIDTH + EDGE * 2.0;

const VIEW_HEIGHT: f64 = DOTTED_MAP_HEIGHT + EDGE * 2.0;

const DEFAULT_DOT_SIZE: f64 = 0.5;

fn view_box_of() -> String {
    let start = -EDGE;
    format!("{start} {start} {VIEW_WIDTH} {VIEW_HEIGHT}")
}

/// A world map drawn in dots from a pre-generated grid: one path whose
/// round-capped dashes put a dot on every grid unit of land.
#[component]
pub fn DottedMap(
    /// The width of each dot, in grid units.
    #[props(default = DEFAULT_DOT_SIZE)]
    dot_size: f64,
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
            }
        }
    }
}
