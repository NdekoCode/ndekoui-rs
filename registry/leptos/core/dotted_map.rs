use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::dotted_map_points::{
    DOTTED_MAP_BOUNDS, DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DottedMapMarker {
    pub lat: f64,
    pub lng: f64,
    pub label: Option<String>,
    pub pulse: Option<bool>,
}

#[derive(Clone, PartialEq)]
struct PlacedMarker {
    marker: DottedMapMarker,
    x: f64,
    y: f64,
}

const EDGE: f64 = 0.5;

const VIEW_WIDTH: f64 = DOTTED_MAP_WIDTH + EDGE * 2.0;

const VIEW_HEIGHT: f64 = DOTTED_MAP_HEIGHT + EDGE * 2.0;

const DEFAULT_DOT_SIZE: f64 = 0.5;

const DEFAULT_MARKER_SIZE: f64 = 1.1;

const LONGITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lng_max - DOTTED_MAP_BOUNDS.lng_min;

const LATITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lat_max - DOTTED_MAP_BOUNDS.lat_min;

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

fn marker_view(placed: PlacedMarker, index: usize, radius: f64, is_pulsing: bool) -> impl IntoView {
    let PlacedMarker { x, y, .. } = placed;
    let pulse = is_pulsing.then(|| {
        view! {
            <circle
                cx=x
                cy=y
                r=radius
                fill="currentColor"
                opacity="0.45"
                aria-hidden="true"
                style=pulse_style_of(index)
                class=PULSE_CLASS
            />
        }
    });
    view! {
        <g class="text-primary">
            {pulse} <circle cx=x cy=y r=radius fill="currentColor" />
        </g>
    }
}

fn label_view(placed: &PlacedMarker) -> Option<impl IntoView + use<>> {
    let label = placed.marker.label.clone()?;
    let style = label_style_of(placed);
    Some(view! {
        <span style=style class=LABEL_CLASS>
            {label}
        </span>
    })
}

#[component]
pub fn DottedMap(
    #[prop(into, optional)] markers: Signal<Vec<DottedMapMarker>>,
    #[prop(into, optional)] pulse: Signal<bool>,
    #[prop(into, default = Signal::stored(DEFAULT_DOT_SIZE))] dot_size: Signal<f64>,
    #[prop(into, default = Signal::stored(DEFAULT_MARKER_SIZE))] marker_size: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] dot_class: MaybeProp<String>,
    #[prop(into, default = "World map".into())] label: Signal<String>,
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
    let placed_markers = Memo::new(move |_| {
        let markers = markers.get();
        markers.into_iter().map(placed).collect::<Vec<_>>()
    });
    let marks = move || {
        let radius = marker_size.get() / 2.0;
        let pulses_by_default = pulse.get();
        let numbered = placed_markers.get().into_iter().enumerate();
        let marks = numbered.map(|(index, placed)| {
            let is_pulsing = placed.marker.pulse.unwrap_or(pulses_by_default);
            marker_view(placed, index, radius, is_pulsing)
        });
        marks.collect_view()
    };
    let labels = move || {
        let placed = placed_markers.get();
        placed.iter().map(label_view).collect_view()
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
                {marks}
            </svg>
            {labels}
        </div>
    }
}
