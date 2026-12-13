use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into, default = Signal::stored(DEFAULT_DOT_SIZE))]
    dot_size: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Classes of the dots, such as their colour.
    #[prop(into, optional)]
    dot_class: MaybeProp<String>,
    /// What screen readers say of the map.
    #[prop(into, default = "World map".into())]
    label: Signal<String>,
) -> impl IntoView {
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative w-full", &caller_class])
    };
    let stroke_width = move || dot_size.get().to_string();
    let dots_class = move || {
        let caller_class = dot_class.get().unwrap_or_default();
        cn(&["text-foreground/20", &caller_class])
    };
    view! {
        <div class=root_class>
            <svg viewBox=view_box_of() role="img" aria-label=move || label.get() class="block h-auto w-full">
                <path
                    d=DOTTED_MAP_PATH
                    fill="none"
                    stroke="currentColor"
                    stroke-width=stroke_width
                    stroke-linecap="round"
                    stroke-dasharray="0 1"
                    class=dots_class
                />
            </svg>
        </div>
    }
}
