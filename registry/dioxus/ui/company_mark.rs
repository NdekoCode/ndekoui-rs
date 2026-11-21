use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::seeded::{hash_of, picked_from};

const COMPANY_MARK: &str =
    "hairline-ring inline-flex shrink-0 items-center justify-center ring-inset";

/// The role of a mark that has a name.
const IMAGE_ROLE: &str = "img";

/// The value of `aria-hidden` on a decorative mark.
const HIDDEN: &str = "true";

const LEAF_OUTLINE: &str = "M12 21C6.5 17.5 5 11 12 3c7 8 5.5 14.5 0 18Z";

/// The ink colour, which always fills its square.
const INK: &str = "#18181b";

/// Colours a company would pick for itself. They belong to the mark, so
/// they stay the same in both themes.
const COLORS: [&str; 12] = [
    "#8b5cf6", "#e5484d", "#0f9b8e", INK, "#2f9e5b", "#52607a", "#c28a04", "#c2379a", "#5b5bd6",
    "#2f4fc4", "#0b84f3", "#f26b21",
];

/// A name lands on a position of this list, so the order is part of the
/// design: moving a shape changes whose mark it is.
const SHAPES: [Shape; 16] = [
    Shape::Hexagon,
    Shape::Sunrise,
    Shape::Leaf,
    Shape::Arch,
    Shape::Pinwheel,
    Shape::Tiles,
    Shape::Orbit,
    Shape::Bars,
    Shape::Stack,
    Shape::Drop,
    Shape::Petals,
    Shape::Chevrons,
    Shape::Quarters,
    Shape::Peaks,
    Shape::Split,
    Shape::Waves,
];

/// Most companies fill their square with their colour; one in three draws
/// in colour on a plain square.
const PLATES: [Plate; 3] = [Plate::Solid, Plate::Solid, Plate::Paper];

const SHAPE_SHIFT: u32 = 14;
const COLOR_SHIFT: u32 = 1;
const PLATE_SHIFT: u32 = 20;

/// The size of a company mark, from the height of a line of small text to a
/// list's leading picture.
#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompanyMarkSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl CompanyMarkSize {
    /// The classes of the size: its square and its corners.
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-4 rounded-[4px]",
            Self::Md => "size-5 rounded-[5px]",
            Self::Lg => "size-7 rounded-md",
        }
    }
}

/// The shape a mark draws in its square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Hexagon,
    Sunrise,
    Leaf,
    Arch,
    Pinwheel,
    Tiles,
    Orbit,
    Bars,
    Stack,
    Drop,
    Petals,
    Chevrons,
    Quarters,
    Peaks,
    Split,
    Waves,
}

/// How a mark wears its colour: filling its square, or drawn on a plain one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plate {
    Solid,
    Paper,
}

impl Plate {
    fn class(self) -> &'static str {
        match self {
            Self::Solid => "bg-(--mark) text-white ring-black/10 dark:ring-white/15",
            Self::Paper => {
                "bg-card ring-border text-(--mark) dark:text-[color-mix(in_oklab,var(--mark)_72%,white)]"
            }
        }
    }
}

/// What a seed draws: its shape, its colour and its plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    shape: Shape,
    color: &'static str,
    plate: Plate,
}

/// The entry of a list the hash lands on, as `pickedFrom` gives it. The
/// lists of a mark are never empty.
fn landed_on<T: Copy>(list: &[T], hash: u32, shift: u32) -> T {
    let first = list[0];
    let picked = picked_from(list, hash, shift);
    let Some(entry) = picked else {
        return first;
    };
    *entry
}

/// Ink on a plain square disappears in the dark theme, so the ink colour
/// always fills its square.
fn plate_of(hash: u32, color: &str) -> Plate {
    let is_ink = color == INK;
    if is_ink {
        return Plate::Solid;
    }
    landed_on(&PLATES, hash, PLATE_SHIFT)
}

fn mark_of(seed: &str) -> Mark {
    let hash = hash_of(seed);
    let shape = landed_on(&SHAPES, hash, SHAPE_SHIFT);
    let color = landed_on(&COLORS, hash, COLOR_SHIFT);
    let plate = plate_of(hash, color);
    Mark {
        shape,
        color,
        plate,
    }
}

/// Whether the title names the mark: an empty one does not, as in ndekoui.
fn is_named(title: Option<&str>) -> bool {
    let Some(text) = title else {
        return false;
    };
    !text.is_empty()
}

fn role_of(is_named: bool) -> Option<&'static str> {
    if is_named {
        return Some(IMAGE_ROLE);
    }
    None
}

fn hidden_of(is_named: bool) -> Option<&'static str> {
    if is_named {
        return None;
    }
    Some(HIDDEN)
}

/// The value of the mark's `style`: its colour, for its classes.
fn mark_style_of(mark: Mark) -> String {
    format!("--mark:{}", mark.color)
}

/// The drawing of a shape, on a 24 by 24 grid.
fn shape_view(shape: Shape) -> Element {
    match shape {
        Shape::Hexagon => rsx! {
            path {
                "fill-rule": "evenodd",
                "d": "M12 2.5 20.5 7.25v9.5L12 21.5l-8.5-4.75v-9.5ZM12 8l-3.5 2v4l3.5 2 3.5-2v-4Z",
            }
        },
        Shape::Sunrise => rsx! {
            path { "d": "M4.5 14a7.5 7.5 0 0 1 15 0Z" }
            rect {
                "x": "3",
                "y": "16.5",
                "width": "18",
                "height": "3",
                "rx": "1.5",
                "opacity": "0.55",
            }
        },
        Shape::Leaf => rsx! {
            path {
                "d": LEAF_OUTLINE,
                "opacity": "0.55",
                "transform": "rotate(-28 12 21)",
            }
            path { "d": LEAF_OUTLINE, "transform": "rotate(24 12 21)" }
        },
        Shape::Arch => rsx! {
            path { "d": "M4 20V12a8 8 0 0 1 16 0v8h-4.5v-8a3.5 3.5 0 0 0-7 0v8Z" }
        },
        Shape::Pinwheel => rsx! {
            path { "d": "M12 3.5a4.25 4.25 0 0 1 0 8.5Z" }
            path { "d": "M20.5 12a4.25 4.25 0 0 1-8.5 0Z", "opacity": "0.6" }
            path { "d": "M12 20.5a4.25 4.25 0 0 1 0-8.5Z" }
            path { "d": "M3.5 12a4.25 4.25 0 0 1 8.5 0Z", "opacity": "0.6" }
        },
        Shape::Tiles => rsx! {
            rect {
                "x": "3",
                "y": "3",
                "width": "8",
                "height": "8",
                "rx": "2",
            }
            rect {
                "x": "13",
                "y": "3",
                "width": "8",
                "height": "8",
                "rx": "4",
                "opacity": "0.6",
            }
            rect {
                "x": "3",
                "y": "13",
                "width": "8",
                "height": "8",
                "rx": "4",
                "opacity": "0.6",
            }
            rect {
                "x": "13",
                "y": "13",
                "width": "8",
                "height": "8",
                "rx": "2",
            }
        },
        Shape::Orbit => rsx! {
            circle {
                "cx": "12",
                "cy": "12",
                "r": "7.5",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2.5",
            }
            circle { "cx": "18.5", "cy": "6", "r": "2.5" }
        },
        Shape::Bars => rsx! {
            rect {
                "x": "4",
                "y": "12",
                "width": "4",
                "height": "8",
                "rx": "2",
                "opacity": "0.5",
            }
            rect {
                "x": "10",
                "y": "8",
                "width": "4",
                "height": "12",
                "rx": "2",
                "opacity": "0.75",
            }
            rect {
                "x": "16",
                "y": "4",
                "width": "4",
                "height": "16",
                "rx": "2",
            }
        },
        Shape::Stack => rsx! {
            rect {
                "x": "3",
                "y": "4",
                "width": "18",
                "height": "4",
                "rx": "2",
            }
            rect {
                "x": "5",
                "y": "10",
                "width": "14",
                "height": "4",
                "rx": "2",
                "opacity": "0.7",
            }
            rect {
                "x": "7",
                "y": "16",
                "width": "10",
                "height": "4",
                "rx": "2",
                "opacity": "0.45",
            }
        },
        Shape::Drop => rsx! {
            path {
                "fill-rule": "evenodd",
                "d": "M12 3c4 4.8 6.5 8 6.5 11.5a6.5 6.5 0 0 1-13 0C5.5 11 8 7.8 12 3Zm0 9a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5Z",
            }
        },
        Shape::Petals => rsx! {
            g { "opacity": "0.8",
                circle { "cx": "12", "cy": "7", "r": "4.5" }
                circle { "cx": "12", "cy": "17", "r": "4.5" }
                circle { "cx": "7", "cy": "12", "r": "4.5" }
                circle { "cx": "17", "cy": "12", "r": "4.5" }
            }
        },
        Shape::Chevrons => rsx! {
            g {
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2.8",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                path { "d": "m5 6 6 6-6 6", "opacity": "0.55" }
                path { "d": "m12 6 6 6-6 6" }
            }
        },
        Shape::Quarters => rsx! {
            path { "d": "M11 11V2a9 9 0 0 0-9 9Z" }
            path { "d": "M13 2h9a9 9 0 0 1-9 9Z", "opacity": "0.6" }
            path { "d": "M2 13h9a9 9 0 0 1-9 9Z", "opacity": "0.6" }
            path { "d": "M22 22v-9a9 9 0 0 0-9 9Z" }
        },
        Shape::Peaks => rsx! {
            path { "d": "M2 19 9 6l7 13Z" }
            path { "d": "m11 19 5.5-9 5.5 9Z", "opacity": "0.55" }
        },
        Shape::Split => rsx! {
            circle {
                "cx": "12",
                "cy": "12",
                "r": "8.5",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2",
            }
            path { "d": "M12 3.5a8.5 8.5 0 0 1 0 17Z" }
        },
        Shape::Waves => rsx! {
            g {
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2.6",
                "stroke-linecap": "round",
                path { "d": "M3 9c3-3.2 6-3.2 9 0s6 3.2 9 0" }
                path {
                    "d": "M3 15.5c3-3.2 6-3.2 9 0s6 3.2 9 0",
                    "opacity": "0.55",
                }
            }
        },
    }
}

/// The mark of a company that has no logo to show: a shape and a colour
/// drawn from its name, in the square a real logo would fill. A known
/// product wears its own mark through `BrandTile` instead.
#[component]
pub fn CompanyMark(
    /// The name of the company, or its id when the name can change. The same
    /// text gives the same mark everywhere.
    #[props(into)]
    seed: String,
    #[props(default)] size: CompanyMarkSize,
    /// The accessible name. Without it the mark is decorative, for a row
    /// that already names the company.
    #[props(into)]
    title: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mark = mark_of(&seed);
    let style = mark_style_of(mark);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        COMPANY_MARK,
        mark.plate.class(),
        size.class(),
        &caller_classes,
    ]);
    let has_name = is_named(title.as_deref());
    let role = role_of(has_name);
    let hidden = hidden_of(has_name);
    let shape = shape_view(mark.shape);

    rsx! {
        span {
            "role": role,
            "aria-label": title,
            "aria-hidden": hidden,
            style,
            class: classes,
            svg {
                "viewBox": "0 0 24 24",
                "fill": "currentColor",
                "focusable": "false",
                "aria-hidden": "true",
                class: "size-[62%]",
                {shape}
            }
        }
    }
}
