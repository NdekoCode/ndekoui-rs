use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::DownloadIcon;

use crate::components::avatar_art::{
    ArtOptions, ArtShape, ArtStyle, AvatarArt, avatar_data_url, avatar_svg,
};
use crate::components::button::Button;
use crate::components::copy_button::CopyButton;
use crate::components::segments::{Segment, Segments};
use crate::components::slider::Slider;

use self::parts::art_option::CARD;

const SEED: &str = "Wen Zhao";

const FILE_NAME: &str = "avatar-wen-zhao.svg";

const SIZES: [u32; 5] = [32, 64, 128, 256, 512];

const CHECKER: &str = "bg-[conic-gradient(var(--checker)_25%,transparent_0_50%,var(--checker)_0_75%,transparent_0)] [--checker:color-mix(in_oklab,var(--foreground)_5%,transparent)] bg-size-[1rem_1rem]";

fn art_of(shape: ArtShape) -> ArtOptions {
    ArtOptions::new(SEED, ArtStyle::Face)
        .with_palette(3)
        .with_shape(shape)
}

fn shape_named(id: &str) -> ArtShape {
    match id {
        "rounded" => ArtShape::Rounded,
        "square" => ArtShape::Square,
        _ => ArtShape::Circle,
    }
}

fn shape_segments() -> Vec<Segment> {
    vec![
        Segment::new("circle", "Circle"),
        Segment::new("rounded", "Rounded"),
        Segment::new("square", "Square"),
    ]
}

fn size_at(step: usize) -> u32 {
    SIZES[step.min(SIZES.len() - 1)]
}

fn step_of(values: &[f64]) -> usize {
    let first = values.first().copied().unwrap_or_default();
    first.round() as usize
}

fn preview_style_of(size: u32) -> String {
    let shown = size.min(192);
    format!("width:{shown}px;height:{shown}px")
}

fn weight_of(svg: &str) -> String {
    let kilobytes = svg.len() as f64 / 1000.0;
    format!("{kilobytes:.1} kB")
}

#[component]
pub fn AvatarGenerator05() -> Element {
    let mut step = use_signal(|| 2_usize);
    let mut shape_id = use_signal(|| "circle".to_string());
    let size = size_at(step());
    let options = art_of(shape_named(&shape_id.read()));
    let svg = avatar_svg(&options, size);
    let is_reduced = size > 192;
    rsx! {
        section { aria_label: "Export the avatar", class: cn(&[CARD, "flex w-full max-w-md flex-col gap-4 p-4"]),
            div { class: cn(&["relative flex h-56 items-center justify-center rounded-lg max-sm:h-64", CHECKER]),
                div { class: "flex", style: preview_style_of(size),
                    AvatarArt { options: options.clone(), label: "Avatar of {SEED}", class: "size-full" }
                }
                if is_reduced {
                    span { class: "text-muted-foreground absolute right-2.5 bottom-2 text-xs", "Shown smaller" }
                }
            }
            div { class: "flex flex-col gap-3",
                div { class: "flex items-center justify-between text-[13px]",
                    span { "Size" }
                    span { class: "tabular-nums", "{size} by {size} px" }
                }
                Slider {
                    value: vec![step() as f64],
                    max: (SIZES.len() - 1) as f64,
                    large_step: 1.0,
                    thumb_labels: vec!["Size".to_string()],
                    on_value_change: move |values: Vec<f64>| step.set(step_of(&values)),
                }
                Segments {
                    label: "Shape",
                    value: shape_id(),
                    segments: shape_segments(),
                    on_value_change: move |id| shape_id.set(id),
                }
            }
            div { class: "bg-foreground/[0.03] flex items-start gap-2 rounded-lg p-2.5",
                code { class: "text-muted-foreground line-clamp-3 min-w-0 flex-1 font-mono text-xs break-all", "{svg}" }
                CopyButton { text: svg.clone(), label: "Copy the SVG" }
            }
            div { class: "flex items-center justify-between gap-3",
                span { class: "text-muted-foreground text-xs tabular-nums", "SVG, {weight_of(&svg)}" }
                Button { href: avatar_data_url(&options, size), "download": FILE_NAME,
                    DownloadIcon {}
                    "Download SVG"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
