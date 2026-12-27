use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{DiceIcon, UndoIcon};

use crate::components::avatar_art::{
    ArtOptions, ArtPalette, ArtShape, ArtStyle, AvatarArt, FaceChoices, FaceFeature, PALETTES,
};
use crate::components::button::{Button, ButtonVariant};

use self::parts::art_option::{ArtOption, CARD};

const SEED: &str = "builder";

const TAB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/30 h-7 shrink-0 cursor-pointer rounded-md px-2.5 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] aria-selected:bg-card aria-selected:text-foreground aria-selected:hairline-ring aria-selected:ring-border";

const GROUND: &str = "hairline-ring ring-foreground/10 focus-visible:ring-ring/50 size-6 cursor-pointer rounded-full outline-none transition-[scale] duration-150 active:scale-90 focus-visible:ring-[3px] aria-pressed:ring-2 aria-pressed:ring-foreground/60";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    face: FaceChoices,
    palette: usize,
}

fn first_look() -> Look {
    let face = FaceChoices::default()
        .with(FaceFeature::Skin, 2)
        .with(FaceFeature::Hair, 1)
        .with(FaceFeature::HairColor, 1)
        .with(FaceFeature::Eyes, 0)
        .with(FaceFeature::Mouth, 0)
        .with(FaceFeature::Extra, 1);
    Look { face, palette: 0 }
}

fn drawn_look(number: usize) -> Look {
    let mut face = FaceChoices::default();
    for (index, feature) in FaceFeature::ALL.into_iter().enumerate() {
        let count = feature.choices().len();
        let choice = (number * (index * 2 + 3) + index) % count;
        face = face.with(feature, choice);
    }
    Look {
        face,
        palette: number % PALETTES.len(),
    }
}

fn art_of(look: Look) -> ArtOptions {
    let options = ArtOptions::new(SEED, ArtStyle::Face).with_face(look.face);
    options.with_palette(look.palette)
}

fn with_choice(look: Look, feature: FaceFeature, choice: usize) -> Look {
    Look {
        face: look.face.with(feature, choice),
        ..look
    }
}

fn ground_style_of(palette: &ArtPalette) -> String {
    let ground = palette.ground;
    format!("background:{ground}")
}

#[component]
pub fn AvatarGenerator02() -> Element {
    let mut look = use_signal(first_look);
    let mut history = use_signal(Vec::<Look>::new);
    let mut feature = use_signal(|| FaceFeature::Hair);
    let mut number = use_signal(|| 1_usize);
    let current = look();
    let mut change = move |next: Look| {
        let before = *look.peek();
        if before == next {
            return;
        }
        history.write().push(before);
        look.set(next);
    };
    let undo = move |_| {
        let before = history.write().pop();
        if let Some(before) = before {
            look.set(before);
        }
    };
    let draw = move |_| {
        let next = *number.peek() + 1;
        number.set(next);
        change(drawn_look(next));
    };
    rsx! {
        section { aria_label: "Avatar builder", class: cn(&[CARD, "grid w-full max-w-2xl gap-1.5 p-1.5 sm:grid-cols-[15rem_1fr]"]),
            div { class: "bg-foreground/[0.03] flex flex-col items-center gap-5 rounded-lg px-4 py-6",
                AvatarArt { options: art_of(current), label: "Your avatar", class: "size-36" }
                div { role: "group", aria_label: "Background", class: "flex gap-2",
                    for (index, palette) in PALETTES.iter().enumerate() {
                        button {
                            key: "{palette.name}",
                            r#type: "button",
                            aria_pressed: "{index == current.palette}",
                            aria_label: palette.name,
                            class: GROUND,
                            style: ground_style_of(palette),
                            onclick: move |_| change(Look { palette: index, ..current }),
                        }
                    }
                }
                div { class: "mt-auto flex gap-2",
                    Button { variant: ButtonVariant::Outline, onclick: draw,
                        DiceIcon {}
                        "Surprise me"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        disabled: history.read().is_empty(),
                        onclick: undo,
                        UndoIcon {}
                        "Undo"
                    }
                }
            }
            div { class: "flex min-w-0 flex-col gap-3 p-2",
                div { role: "tablist", aria_label: "Part of the face", class: "bg-foreground/[0.04] flex gap-0.5 overflow-x-auto rounded-lg p-0.5",
                    for choice in FaceFeature::ALL {
                        button {
                            key: "{choice.label()}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{feature() == choice}",
                            class: TAB,
                            onclick: move |_| feature.set(choice),
                            {choice.label()}
                        }
                    }
                }
                div {
                    key: "{feature().label()}",
                    role: "group",
                    aria_label: feature().label(),
                    class: "grid min-h-56 grid-cols-3 content-start gap-1 transition-opacity duration-150 starting:opacity-0",
                    for (index, label) in feature().choices().iter().enumerate() {
                        ArtOption {
                            key: "{label}",
                            options: art_of(with_choice(current, feature(), index)).with_shape(ArtShape::Rounded),
                            label: *label,
                            is_selected: current.face.of(feature(), SEED) == index,
                            on_pick: move |_| change(with_choice(current, feature(), index)),
                            class: "size-16",
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
