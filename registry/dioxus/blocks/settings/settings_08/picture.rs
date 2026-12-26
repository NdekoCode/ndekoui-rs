use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ShuffleIcon;

use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, AvatarArt, FaceFeature, PALETTES};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::model::Editor;

const SWATCH: &str = "focus-visible:ring-ring/25 cursor-pointer rounded-full p-0.5 outline-none transition-[box-shadow,scale] duration-150 focus-visible:ring-[3px] active:scale-95 motion-reduce:transition-none";

const PART: &str = "bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col rounded-lg px-3 py-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn ring_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "ring-primary ring-2";
    }
    "ring-0"
}

fn style_segments() -> Vec<Segment> {
    let styles = ArtStyle::ALL.into_iter();
    let segments = styles.map(|style| Segment::new(style.label(), style.label()));
    segments.collect()
}

#[component]
fn PaletteChoice(index: usize, editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let is_chosen = editor.read().draft.palette == index;
    let options: ArtOptions = editor.read().draft.art().with_palette(index);
    let name = PALETTES[index].name;
    rsx! {
        button {
            r#type: "button",
            aria_label: "{name} colors",
            aria_pressed: "{is_chosen}",
            onclick: move |_| editor.write().change_palette(index),
            class: cn(&[SWATCH, ring_of(is_chosen)]),
            AvatarArt { options, class: "size-9" }
        }
    }
}

#[component]
pub fn Picture(editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let draft = editor.read().draft.clone();
    rsx! {
        section { class: "flex flex-col gap-4",
            div { class: "flex items-center gap-4",
                AvatarArt { options: draft.art(), label: "Your picture", class: "size-20 shrink-0" }
                div { class: "flex min-w-0 flex-col items-start gap-2",
                    div {
                        h2 { class: "text-sm font-medium", "Picture" }
                        p { class: "text-muted-foreground text-xs", "Shown next to everything you write." }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| editor.write().shuffle(),
                        ShuffleIcon {}
                        "Try another"
                    }
                }
            }
            Segments {
                label: "Picture style",
                value: draft.style.label(),
                segments: style_segments(),
                on_value_change: move |label: String| editor.write().change_style(&label),
                class: "max-w-full overflow-x-auto",
            }
            div { role: "group", aria_label: "Picture colors", class: "flex flex-wrap gap-1.5",
                for index in 0..PALETTES.len() {
                    PaletteChoice { key: "{index}", index, editor }
                }
            }
            if draft.has_face() {
                div { class: "grid grid-cols-2 gap-2 @lg:grid-cols-3",
                    for feature in FaceFeature::ALL {
                        button {
                            key: "{feature.label()}",
                            r#type: "button",
                            class: PART,
                            onclick: move |_| editor.write().next_choice(feature),
                            span { class: "text-muted-foreground text-xs", "{feature.label()}" }
                            span { class: "truncate text-[13px] font-medium", "{editor.read().choice_label(feature)}" }
                        }
                    }
                }
            }
        }
    }
}
