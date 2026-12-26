use leptos::prelude::*;
use ndekoui_leptos::cn;

const NOTCH_PX: f64 = 7.0;

const SCALLOP_PX: f64 = 5.0;

const SCALLOP_STEP_PX: f64 = 16.0;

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

pub fn ticket_outline_filter() -> String {
    OUTLINE_SHADOWS.join(" ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TearDirection {
    Row,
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
