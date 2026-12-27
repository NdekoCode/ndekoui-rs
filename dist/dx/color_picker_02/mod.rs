use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::FolderIcon;

use crate::components::color_picker::{Color, ColorSwatches};

use self::parts::surface::{CARD, color_of, owned};

struct Family {
    name: &'static str,
    colors: [&'static str; 6],
}

static FAMILIES: [Family; 4] = [
    Family {
        name: "Calm",
        colors: [
            "#0F766E", "#0E7490", "#0369A1", "#4338CA", "#64748B", "#57534E",
        ],
    },
    Family {
        name: "Warm",
        colors: [
            "#B91C1C", "#C2410C", "#B45309", "#A16207", "#9F1239", "#7C2D12",
        ],
    },
    Family {
        name: "Bright",
        colors: [
            "#EF4444", "#F59E0B", "#22C55E", "#06B6D4", "#6366F1", "#EC4899",
        ],
    },
    Family {
        name: "Soft",
        colors: [
            "#FCA5A5", "#FCD34D", "#86EFAC", "#67E8F9", "#A5B4FC", "#F9A8D4",
        ],
    },
];

fn family_of(color: Color) -> &'static str {
    let hex = color.hex();
    let found = FAMILIES.iter().find(|family| {
        let mut colors = family.colors.iter();
        colors.any(|text| text.eq_ignore_ascii_case(&hex))
    });
    found.map_or("Custom", |family| family.name)
}

fn folder_style_of(color: Color) -> String {
    let hex = color.hex();
    format!("color:{hex};background:color-mix(in oklab,{hex} 14%,transparent)")
}

fn step_of(key: &str) -> Option<isize> {
    match key {
        "ArrowRight" => Some(1),
        "ArrowLeft" => Some(-1),
        "ArrowDown" => Some(6),
        "ArrowUp" => Some(-6),
        _ => None,
    }
}

fn moved(color: Color, step: isize) -> Color {
    let texts: Vec<&str> = FAMILIES.iter().flat_map(|family| family.colors).collect();
    let hex = color.hex();
    let index = texts
        .iter()
        .position(|text| text.eq_ignore_ascii_case(&hex));
    let count = texts.len() as isize;
    let next = (index.unwrap_or(0) as isize + step).rem_euclid(count);
    color_of(texts[next as usize])
}

#[component]
pub fn ColorPicker02() -> Element {
    let mut color = use_signal(|| color_of(FAMILIES[0].colors[1]));
    let press_key = move |event: KeyboardEvent| {
        let Some(step) = step_of(&event.key().to_string()) else {
            return;
        };
        event.prevent_default();
        let next = moved(*color.peek(), step);
        color.set(next);
    };
    rsx! {
        section { aria_label: "Folder color", class: cn(&[CARD, "flex w-full max-w-xs flex-col gap-4 p-4"]),
            div { class: "flex items-center gap-3",
                span { class: "flex size-10 items-center justify-center rounded-lg transition-colors duration-150", style: folder_style_of(color()),
                    FolderIcon { class: "size-5" }
                }
                div { class: "flex min-w-0 flex-col",
                    span { class: "truncate text-sm font-medium", "Invoices 2026" }
                    span { role: "status", class: "text-muted-foreground text-xs tabular-nums", "{family_of(color())}, {color().hex()}" }
                }
            }
            div { class: "flex flex-col gap-3", onkeydown: press_key,
                for family in FAMILIES.iter() {
                    div { key: "{family.name}", class: "flex items-center gap-3",
                        span { class: "text-muted-foreground w-12 text-xs", {family.name} }
                        ColorSwatches {
                            label: family.name,
                            colors: owned(&family.colors),
                            value: color(),
                            on_pick: move |next| color.set(next),
                        }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "Arrow keys move through the colors." }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
