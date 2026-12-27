use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::avatar_art::{
    ArtOptions, ArtPalette, ArtShape, ArtStyle, AvatarArt, PALETTES,
};
use crate::components::segments::{Segment, Segments};

use self::parts::art_option::CARD;

const SEED: &str = "Tidal Paper Co";

const PALETTE_ROW: &str = "focus-visible:ring-ring/30 flex w-full cursor-pointer items-center gap-3 rounded-md px-2.5 py-2 text-left text-[13px] outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] aria-pressed:bg-foreground/[0.06]";

const STYLES: [ArtStyle; 4] = [
    ArtStyle::Tiles,
    ArtStyle::Rings,
    ArtStyle::Pixel,
    ArtStyle::Critter,
];

fn art_of(style: ArtStyle, palette: Option<usize>, shape: ArtShape) -> ArtOptions {
    let options = ArtOptions::new(SEED, style).with_shape(shape);
    ArtOptions { palette, ..options }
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

fn dot_style_of(color: &str) -> String {
    format!("background:{color}")
}

fn colors_of(palette: &ArtPalette) -> Vec<&'static str> {
    let mut colors = vec![palette.ground];
    colors.extend(palette.colors);
    colors
}

fn drawn_name() -> &'static str {
    let options = ArtOptions::new(SEED, ArtStyle::Tiles);
    PALETTES[options.palette_index()].name
}

#[component]
fn PaletteRow(
    name: &'static str,
    hint: Option<String>,
    colors: Vec<&'static str>,
    is_chosen: bool,
    on_pick: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{is_chosen}",
            class: PALETTE_ROW,
            onclick: move |_| on_pick.call(()),
            span { class: "min-w-0 flex-1 truncate", "{name}" }
            if let Some(hint) = hint {
                span { class: "text-muted-foreground text-xs", "{hint}" }
            }
            span { class: "flex -space-x-1",
                for color in colors {
                    span { key: "{color}", class: "ring-card size-4 rounded-full ring-2", style: dot_style_of(color) }
                }
            }
            span { class: "text-primary-ink flex size-3.5 [&_svg]:size-3.5",
                if is_chosen {
                    CheckIcon {}
                }
            }
        }
    }
}

#[component]
pub fn AvatarGenerator04() -> Element {
    let mut palette = use_signal(|| Some(1_usize));
    let mut shape_id = use_signal(|| "rounded".to_string());
    let shape = shape_named(&shape_id.read());
    rsx! {
        section { aria_label: "Avatar palette", class: cn(&[CARD, "grid w-full max-w-2xl gap-1.5 p-1.5 sm:grid-cols-2"]),
            div { class: "bg-foreground/[0.03] flex flex-col justify-between gap-6 rounded-lg p-5",
                div { class: "grid grid-cols-2 justify-items-center gap-5",
                    for style in STYLES {
                        AvatarArt {
                            key: "{style.label()}",
                            options: art_of(style, palette(), shape),
                            label: "{style.label()} style",
                            class: "size-20",
                        }
                    }
                }
                div { class: "bg-card hairline-ring ring-border flex items-center gap-2.5 rounded-lg p-2.5",
                    AvatarArt { options: art_of(ArtStyle::Tiles, palette(), shape), class: "size-8" }
                    div { class: "flex min-w-0 flex-col",
                        span { class: "truncate text-[13px] font-medium", {SEED} }
                        span { class: "text-muted-foreground truncate text-xs", "Fictional workspace, 12 members" }
                    }
                }
            }
            div { class: "flex flex-col gap-3 p-2",
                Segments {
                    label: "Shape",
                    value: shape_id(),
                    segments: shape_segments(),
                    on_value_change: move |id| shape_id.set(id),
                }
                div { role: "group", aria_label: "Palette", class: "flex flex-col gap-0.5",
                    PaletteRow {
                        name: "From the name",
                        hint: drawn_name().to_string(),
                        colors: Vec::new(),
                        is_chosen: palette().is_none(),
                        on_pick: move |_| palette.set(None),
                    }
                    for (index, choice) in PALETTES.iter().enumerate() {
                        PaletteRow {
                            key: "{choice.name}",
                            name: choice.name,
                            colors: colors_of(choice),
                            is_chosen: palette() == Some(index),
                            on_pick: move |_| palette.set(Some(index)),
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
