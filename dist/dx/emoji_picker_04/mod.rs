use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BookOpenIcon, BoxIcon, CalendarIcon, ChartBarIcon, CompassIcon, FileTextIcon,
    FlipHorizontalIcon, HeartIcon, Icon, IconProps, LeafIcon, LightbulbIcon, MapPinIcon, MusicIcon,
    PackageIcon, RocketIcon, ShieldIcon, ShuffleIcon, StarIcon, StoreIcon, TargetIcon, Trash2Icon,
    TruckIcon, UsersIcon, WalletIcon, ZapIcon,
};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::segments::{Segment, Segments};

use self::parts::emojis::all_emojis;
use self::parts::picker::{EmojiPicker, use_picker_memory};

const ICONS: [(&str, Icon); 23] = [
    ("Page", FileTextIcon),
    ("Book", BookOpenIcon),
    ("Calendar", CalendarIcon),
    ("Chart", ChartBarIcon),
    ("Compass", CompassIcon),
    ("Box", BoxIcon),
    ("Package", PackageIcon),
    ("Truck", TruckIcon),
    ("Store", StoreIcon),
    ("Wallet", WalletIcon),
    ("Users", UsersIcon),
    ("Target", TargetIcon),
    ("Rocket", RocketIcon),
    ("Idea", LightbulbIcon),
    ("Leaf", LeafIcon),
    ("Heart", HeartIcon),
    ("Star", StarIcon),
    ("Energy", ZapIcon),
    ("Shield", ShieldIcon),
    ("Place", MapPinIcon),
    ("Music", MusicIcon),
    ("Mirror", FlipHorizontalIcon),
    ("Mix", ShuffleIcon),
];

const INKS: [(&str, &str); 6] = [
    ("Plain", "var(--foreground)"),
    ("First", "var(--series-1)"),
    ("Second", "var(--series-2)"),
    ("Third", "var(--series-3)"),
    ("Fourth", "var(--series-4)"),
    ("Fifth", "var(--series-5)"),
];

const RANDOM_STEP: usize = 37;

const PAGE: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-4 rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FACE: &str = "hover:bg-foreground/5 focus-visible:ring-ring/40 data-popup-open:bg-foreground/5 -ml-2 flex size-16 cursor-pointer items-center justify-center rounded-xl outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const GLYPH: &str = "flex items-center justify-center text-5xl leading-none transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-75 starting:opacity-0 [&_svg]:size-11";

const ICON_CELL: &str = "hover:bg-foreground/[0.06] focus-visible:ring-ring/40 aria-pressed:bg-foreground/[0.08] flex aspect-square cursor-pointer items-center justify-center rounded-md outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-5";

const INK: &str = "focus-visible:ring-ring/40 aria-checked:ring-foreground/60 flex size-6 cursor-pointer items-center justify-center rounded-full ring-2 ring-transparent outline-none transition-shadow duration-150 focus-visible:ring-[3px]";

#[derive(Clone, Debug, PartialEq)]
enum Face {
    None,
    Emoji(String),
    Icon(usize),
}

fn kinds() -> Vec<Segment> {
    vec![
        Segment::new("emoji", "Emoji"),
        Segment::new("icon", "Icons"),
    ]
}

fn emoji_after(step: usize) -> String {
    let count = all_emojis().count();
    let index = step * RANDOM_STEP % count;
    let mut emojis = all_emojis();
    let emoji = emojis.nth(index);
    emoji
        .map(|emoji| emoji.glyph.to_string())
        .unwrap_or_default()
}

fn random_face_of(kind: &str, step: usize) -> Face {
    if kind == "icon" {
        return Face::Icon(step * RANDOM_STEP % ICONS.len());
    }
    Face::Emoji(emoji_after(step))
}

fn trigger_label_of(face: &Face) -> &'static str {
    if *face == Face::None {
        return "Add an icon to the page";
    }
    "Change the icon of the page"
}

fn ink_style_of(ink: usize) -> String {
    let (_, color) = INKS[ink];
    format!("color:{color}")
}

fn swatch_style_of(color: &str) -> String {
    format!("background:{color}")
}

fn icon_view(index: usize) -> Element {
    let (_, icon) = ICONS[index];
    icon(IconProps::default())
}

fn face_view(face: &Face, ink: usize) -> Element {
    match face {
        Face::None => rsx! {
            span { class: cn(&[GLYPH, "text-muted-foreground/50"]), FileTextIcon {} }
        },
        Face::Emoji(glyph) => rsx! {
            for glyph in [glyph.clone()] {
                span { key: "{glyph}", class: GLYPH, "{glyph}" }
            }
        },
        Face::Icon(index) => rsx! {
            for index in [*index] {
                span { key: "{index}", class: GLYPH, style: ink_style_of(ink), {icon_view(index)} }
            }
        },
    }
}

#[component]
fn IconShelf(face: Signal<Face>, ink: Signal<usize>, on_pick: EventHandler<usize>) -> Element {
    let mut ink = ink;
    rsx! {
        div { class: "flex flex-col gap-3 p-3",
            div { role: "radiogroup", aria_label: "Colour", class: "flex items-center justify-between",
                for (index, (label, color)) in INKS.into_iter().enumerate() {
                    button {
                        key: "{label}",
                        r#type: "button",
                        role: "radio",
                        aria_label: "{label} colour",
                        aria_checked: "{ink() == index}",
                        class: INK,
                        onclick: move |_| ink.set(index),
                        span { class: "size-4 rounded-full", style: swatch_style_of(color) }
                    }
                }
            }
            div { class: "grid grid-cols-7 gap-1", style: ink_style_of(ink()),
                for (index, (label, _)) in ICONS.into_iter().enumerate() {
                    button {
                        key: "{label}",
                        r#type: "button",
                        aria_label: label,
                        aria_pressed: "{face() == Face::Icon(index)}",
                        class: ICON_CELL,
                        onclick: move |_| on_pick.call(index),
                        {icon_view(index)}
                    }
                }
            }
        }
    }
}

#[component]
pub fn EmojiPicker04() -> Element {
    let memory = use_picker_memory();
    let mut face = use_signal(|| Face::Emoji("🌱".to_string()));
    let mut kind = use_signal(|| "emoji".to_string());
    let ink = use_signal(|| 1_usize);
    let mut step = use_signal(|| 1_usize);
    let mut is_open = use_signal(|| false);
    let shows_icons = kind() == "icon";
    let has_face = face() != Face::None;
    let mut wear = move |next: Face| {
        face.set(next);
        is_open.set(false);
    };
    let shuffle = move |_| {
        let next = random_face_of(&kind.peek(), step());
        face.set(next);
        step += 1;
    };
    rsx! {
        article { class: PAGE,
            Popover {
                open: is_open(),
                on_open_change: move |(open, _): (bool, OpenChangeReason)| is_open.set(open),
                PopoverTrigger { class: FACE, aria_label: trigger_label_of(&face.read()), {face_view(&face.read(), ink())} }
                PopoverContent { align: Align::Start, class: "w-76 max-w-[calc(100vw-2rem)] overflow-hidden p-0",
                    div { class: "flex items-center gap-1 p-2 pb-0",
                        Segments {
                            label: "Kind of icon",
                            value: kind(),
                            segments: kinds(),
                            on_value_change: move |next| kind.set(next),
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            class: "ml-auto",
                            aria_label: "Pick one at random",
                            onclick: shuffle,
                            ShuffleIcon {}
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Remove the icon",
                            disabled: !has_face,
                            onclick: move |_| wear(Face::None),
                            Trash2Icon {}
                        }
                    }
                    if shows_icons {
                        IconShelf { face, ink, on_pick: move |index| wear(Face::Icon(index)) }
                    } else {
                        EmojiPicker { memory, on_pick: move |glyph| wear(Face::Emoji(glyph)) }
                    }
                }
            }
            div { class: "flex flex-col gap-1.5",
                h2 { class: "text-2xl font-semibold text-balance", "Garden plan for spring" }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "What goes in the ground, bed by bed, and who waters it. The icon above follows the page into the sidebar and the links to it."
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
