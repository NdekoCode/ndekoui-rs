use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ClockIcon, PinIcon, PinOffIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::color_picker::{Color, ColorPicker, ColorSwatch};

use self::parts::surface::{CARD, ENTER, color_of, owned};

const MOST_RECENT: usize = 7;

const MOST_SAVED: usize = 7;

const EMPTY_SLOT: &str = "size-6 rounded-md border border-dashed border-foreground/15";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Sky,
    Hill,
    House,
    Roof,
}

impl Part {
    const ALL: [Self; 4] = [Self::Sky, Self::Hill, Self::House, Self::Roof];

    fn label(self) -> &'static str {
        match self {
            Self::Sky => "Sky",
            Self::Hill => "Hill",
            Self::House => "House",
            Self::Roof => "Roof",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Sky => "M0 0H200V110H0Z",
            Self::Hill => "M0 84C40 62 70 64 104 78S170 88 200 70V110H0Z",
            Self::House => "M84 50H128V88H84Z",
            Self::Roof => "M78 52L106 28L134 52Z",
        }
    }
}

type Picture = [Color; 4];

fn first_picture() -> Picture {
    [
        color_of("#BAE6FD"),
        color_of("#4D7C0F"),
        color_of("#FEF3C7"),
        color_of("#B45309"),
    ]
}

fn first_recent() -> Vec<String> {
    owned(&["#B45309", "#FEF3C7", "#4D7C0F", "#BAE6FD"])
}

fn used(recent: &[String], color: Color) -> Vec<String> {
    let hex = color.hex();
    let mut next = vec![hex.clone()];
    let older = recent
        .iter()
        .filter(|kept| !kept.eq_ignore_ascii_case(&hex));
    next.extend(older.cloned());
    next.truncate(MOST_RECENT);
    next
}

fn is_kept(colors: &[String], color: Color) -> bool {
    let hex = color.hex();
    colors.iter().any(|kept| kept.eq_ignore_ascii_case(&hex))
}

fn toggled(colors: &[String], color: Color) -> Vec<String> {
    let hex = color.hex();
    if is_kept(colors, color) {
        let others = colors
            .iter()
            .filter(|kept| !kept.eq_ignore_ascii_case(&hex));
        return others.cloned().collect();
    }
    let mut next = colors.to_vec();
    next.push(hex);
    next
}

#[component]
fn SwatchRow(
    label: &'static str,
    colors: Vec<String>,
    value: Color,
    on_pick: EventHandler<Color>,
) -> Element {
    let slots = MOST_RECENT.saturating_sub(colors.len());
    rsx! {
        div { role: "group", aria_label: label, class: "flex flex-wrap gap-1.5",
            for color in colors {
                span { key: "{color}", class: cn(&["flex", ENTER]),
                    ColorSwatch {
                        color: color.clone(),
                        is_selected: color.eq_ignore_ascii_case(&value.hex()),
                        on_pick: move |next| on_pick.call(next),
                    }
                }
            }
            for slot in 0..slots {
                span { key: "slot-{slot}", aria_hidden: "true", class: EMPTY_SLOT }
            }
        }
    }
}

#[component]
pub fn ColorPicker07() -> Element {
    let mut picture = use_signal(first_picture);
    let mut color = use_signal(|| color_of("#B45309"));
    let mut recent = use_signal(first_recent);
    let mut saved = use_signal(|| owned(&["#0369A1"]));
    let is_saved = is_kept(&saved.read(), color());
    let is_full = saved.read().len() >= MOST_SAVED;
    let mut paint = move |index: usize| {
        let chosen = *color.peek();
        picture.write()[index] = chosen;
        let next = used(&recent.peek(), chosen);
        recent.set(next);
    };
    rsx! {
        section { aria_label: "Recent colors", class: cn(&[CARD, "grid w-full max-w-2xl gap-5 p-4 sm:grid-cols-[1fr_15rem]"]),
            div { class: "flex min-w-0 flex-col gap-4",
                svg {
                    "viewBox": "0 0 200 110",
                    "role": "group",
                    "aria-label": "Picture to color",
                    class: "hairline-ring ring-foreground/10 w-full rounded-lg",
                    for (index, part) in Part::ALL.into_iter().enumerate() {
                        path {
                            key: "{part.label()}",
                            d: part.path(),
                            fill: picture()[index].hex(),
                            "role": "button",
                            "tabindex": "0",
                            "aria-label": "Paint the {part.label()}",
                            class: "focus-visible:stroke-ring cursor-pointer outline-none transition-[fill,opacity] duration-150 hover:opacity-85 focus-visible:stroke-2",
                            onclick: move |_| paint(index),
                            onkeydown: move |event: KeyboardEvent| {
                                if event.key() == Key::Enter {
                                    paint(index);
                                }
                            },
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs", "Choose a color, then press a shape. A color becomes recent once it is used." }
                div { class: "flex flex-col gap-1.5",
                    h4 { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        ClockIcon { class: "size-3.5" }
                        "Recent"
                    }
                    SwatchRow { label: "Recent colors", colors: recent(), value: color(), on_pick: move |next| color.set(next) }
                }
                div { class: "flex flex-col gap-1.5",
                    h4 { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        PinIcon { class: "size-3.5" }
                        "Kept"
                    }
                    SwatchRow { label: "Kept colors", colors: saved(), value: color(), on_pick: move |next| color.set(next) }
                }
            }
            div { class: "flex flex-col gap-3",
                ColorPicker { value: color(), show_alpha: false, on_value_change: move |next| color.set(next) }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: is_full && !is_saved,
                    onclick: move |_| {
                        let next = toggled(&saved.peek(), *color.peek());
                        saved.set(next);
                    },
                    if is_saved {
                        PinOffIcon {}
                        "Stop keeping {color().hex()}"
                    } else {
                        PinIcon {}
                        "Keep {color().hex()}"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
