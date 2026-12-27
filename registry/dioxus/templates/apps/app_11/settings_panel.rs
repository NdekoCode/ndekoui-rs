use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

use super::model::{COUNTS, Picture, Studio};
use super::picture::{PALETTES, RATIOS, STYLES, Style};
use super::picture_view::Drawing;

const CHOICE: &str = "focus-visible:ring-ring/25 cursor-pointer rounded-lg p-1 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const GROUP_TITLE: &str = "text-[13px] font-medium";

const SAMPLE_SEED: u32 = 58;

fn choice_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10 text-primary-ink";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn ratio_segments() -> Vec<Segment> {
    let ratios = RATIOS.into_iter();
    let segments = ratios.map(|ratio| Segment::new(ratio.id(), ratio.id()));
    segments.collect()
}

fn count_segments() -> Vec<Segment> {
    let counts = COUNTS.into_iter();
    let segments = counts.map(|count| Segment::new(count.to_string(), count.to_string()));
    segments.collect()
}

fn sample_of(studio: &Studio, style: Style) -> Picture {
    let mut recipe = studio.recipe;
    recipe.style = style;
    recipe.ratio = RATIOS[1];
    Picture {
        id: 0,
        seed: SAMPLE_SEED,
        prompt: String::new(),
        recipe,
        progress: 100,
        is_saved: false,
    }
}

fn swatch_of(color: &str) -> String {
    format!("background-color:{color}")
}

#[component]
fn StyleChoices(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let current = studio.read().recipe.style;
    rsx! {
        div { role: "group", "aria-label": "Style", class: "grid grid-cols-2 gap-1",
            for style in STYLES {
                button {
                    key: "{style.label()}",
                    r#type: "button",
                    "aria-pressed": "{style == current}",
                    onclick: move |_| studio.write().change_style(style.label()),
                    class: cn(&[CHOICE, choice_look_of(style == current)]),
                    Drawing { picture: sample_of(&studio.read(), style), class: "block w-full rounded-md" }
                    span { class: "block px-1 pt-1 text-xs font-medium", "{style.label()}" }
                }
            }
        }
    }
}

#[component]
fn PaletteChoices(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let current = studio.read().recipe.palette;
    rsx! {
        div { role: "group", "aria-label": "Palette", class: "grid grid-cols-2 gap-1",
            for (index , palette) in PALETTES.iter().enumerate() {
                button {
                    key: "{index}",
                    r#type: "button",
                    "aria-pressed": "{index == current}",
                    onclick: move |_| studio.write().change_palette(index),
                    class: cn(&[CHOICE, choice_look_of(index == current), "flex items-center gap-2 px-2 py-1.5"]),
                    span { "aria-hidden": "true", class: "flex overflow-hidden rounded-full",
                        for color in palette.1 {
                            span { key: "{color}", class: "h-4 w-2", style: swatch_of(color) }
                        }
                    }
                    span { class: "truncate text-xs font-medium", "{palette.0}" }
                }
            }
        }
    }
}

#[component]
pub fn SettingsPanel(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let ratio = studio.read().recipe.ratio;
    let detail = studio.read().recipe.detail;
    let count = studio.read().count;
    rsx! {
        div { class: "flex flex-col gap-6 p-4",
            section { class: "flex flex-col gap-2",
                h2 { class: GROUP_TITLE, "Style" }
                StyleChoices { studio }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: GROUP_TITLE, "Palette" }
                PaletteChoices { studio }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: GROUP_TITLE, "Shape" }
                Segments {
                    label: "Shape",
                    value: ratio.id(),
                    segments: ratio_segments(),
                    on_value_change: move |id: String| studio.write().change_ratio(&id),
                    class: "w-full",
                    item_class: "flex-1",
                }
            }
            section { class: "flex flex-col gap-3",
                div { class: "flex justify-between",
                    h2 { class: GROUP_TITLE, "Detail" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{detail} of 9" }
                }
                Slider {
                    value: vec![f64::from(detail)],
                    min: 1.0,
                    max: 9.0,
                    step: 1.0,
                    thumb_labels: vec!["Detail".to_string()],
                    on_value_change: move |values: Vec<f64>| {
                        if let Some(value) = values.first() {
                            studio.write().change_detail(*value);
                        }
                    },
                }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: GROUP_TITLE, "Pictures" }
                Segments {
                    label: "Pictures",
                    value: count.to_string(),
                    segments: count_segments(),
                    on_value_change: move |id: String| studio.write().change_count(&id),
                    class: "w-full",
                    item_class: "flex-1",
                }
            }
        }
    }
}
