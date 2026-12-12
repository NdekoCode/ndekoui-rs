//! The pieces of a ticket: the mask that notches and scallops each piece,
//! the outline the wrapper draws, and the perforation where pieces meet.

use leptos::prelude::*;
use ndekoui_leptos::cn;

const NOTCH_PX: f64 = 7.0;

const SCALLOP_PX: f64 = 5.0;

const SCALLOP_STEP_PX: f64 = 16.0;

/// Half a pixel of soft edge keeps the curve of a cut from showing steps.
const SOFT_EDGE_PX: f64 = 0.5;

const OUTLINE_SHADOWS: [&str; 5] = [
    "drop-shadow(0 var(--hairline) 0 var(--border))",
    "drop-shadow(0 calc(var(--hairline) * -1) 0 var(--border))",
    "drop-shadow(var(--hairline) 0 0 var(--border))",
    "drop-shadow(calc(var(--hairline) * -1) 0 0 var(--border))",
    "drop-shadow(0 1px 1px rgb(0 0 0 / 0.04))",
];

const PERFORATION: &str =
    "color-mix(in oklab, var(--foreground) 22%, transparent) 0 4px, transparent 4px 8px";

struct MaskLayer {
    image: String,
    size: String,
    repeat: &'static str,
}

fn hole_at(position: &str, radius: f64) -> String {
    let edge = radius + SOFT_EDGE_PX;
    format!("radial-gradient(circle at {position}, transparent {radius}px, black {edge}px)")
}

fn notch_layer_of(corner: &str) -> MaskLayer {
    MaskLayer {
        image: hole_at(corner, NOTCH_PX),
        size: "100% 100%".to_string(),
        repeat: "no-repeat",
    }
}

/// `round` fits a whole number of half circles into the edge, whatever the
/// width of the ticket.
fn scallop_layer() -> MaskLayer {
    MaskLayer {
        image: hole_at("50% 100%", SCALLOP_PX),
        size: format!("{SCALLOP_STEP_PX}px 100%"),
        repeat: "round no-repeat",
    }
}

fn layers_of(corners: &[&str], has_scallops: bool) -> Vec<MaskLayer> {
    let mut layers: Vec<MaskLayer> = corners
        .iter()
        .map(|corner| notch_layer_of(corner))
        .collect();
    if has_scallops {
        layers.push(scallop_layer());
    }
    layers
}

/// The mask of one piece of a ticket, as an inline style: a quarter circle
/// cut out of each named corner (`left top`, or a custom property that
/// holds one, `var(--main-notch)`), so two pieces that meet show a round
/// notch, and a scalloped bottom edge when asked.
pub fn ticket_mask_of(corners: &[&str], has_scallops: bool) -> String {
    let layers = layers_of(corners, has_scallops);
    let images: Vec<&str> = layers.iter().map(|layer| layer.image.as_str()).collect();
    let sizes: Vec<&str> = layers.iter().map(|layer| layer.size.as_str()).collect();
    let repeats: Vec<&str> = layers.iter().map(|layer| layer.repeat).collect();
    let image = images.join(", ");
    let size = sizes.join(", ");
    let repeat = repeats.join(", ");
    format!("mask-image:{image};mask-size:{size};mask-repeat:{repeat};mask-composite:intersect")
}

/// A mask cuts away the ring and the shadow of the piece it shapes. The
/// wrapper of a ticket draws the outline instead, as this `filter` value:
/// one hairline on every side, following each cut.
pub fn ticket_outline_filter() -> String {
    OUTLINE_SHADOWS.join(" ")
}

/// Which way a tear line runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TearDirection {
    /// Across a ticket that tears into a top and a bottom.
    Row,
    /// Down a ticket that tears into a left and a right.
    Column,
}

fn tear_angle_of(direction: TearDirection) -> &'static str {
    if direction == TearDirection::Column {
        return "180deg";
    }
    "90deg"
}

fn tear_size_of(direction: TearDirection) -> &'static str {
    if direction == TearDirection::Column {
        return "block w-px";
    }
    "block h-px"
}

fn tear_style_of(direction: TearDirection) -> String {
    let angle = tear_angle_of(direction);
    format!("background-image:repeating-linear-gradient({angle}, {PERFORATION})")
}

/// The perforation where two pieces of a ticket meet, drawn from one notch
/// to the other.
#[component]
pub fn TearLine(
    direction: TearDirection,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let style = tear_style_of(direction);
    let size = tear_size_of(direction);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[size, &caller_classes])
    };
    view! { <span aria-hidden="true" style=style class=classes></span> }
}
