use gpui::Role;
use ndekoui_gpui::icons::{Ink, ink};
use ndekoui_gpui::prelude::*;

use crate::components::lib::seeded::{hash_of, picked_from};

const LEAF_OUTLINE: &str = "M12 21C6.5 17.5 5 11 12 3c7 8 5.5 14.5 0 18Z";

const INK: u32 = 0x18181B;

const COLORS: [u32; 12] = [
    0x8B5CF6, 0xE5484D, 0x0F9B8E, INK, 0x2F9E5B, 0x52607A, 0xC28A04, 0xC2379A, 0x5B5BD6, 0x2F4FC4,
    0x0B84F3, 0xF26B21,
];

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

const PLATES: [Plate; 3] = [Plate::Solid, Plate::Solid, Plate::Paper];

const SHAPE_SHIFT: u32 = 14;
const COLOR_SHIFT: u32 = 1;
const PLATE_SHIFT: u32 = 20;

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompanyMarkSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl CompanyMarkSize {
    pub fn look(self) -> Look {
        match self {
            Self::Sm => Look::new().size_4().rounded(px(4.0)),
            Self::Md => Look::new().size_5().rounded(px(5.0)),
            Self::Lg => Look::new().size_7().rounded(theme().radius_md),
        }
    }
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plate {
    Solid,
    Paper,
}

fn ring_line(look: Look, color: Hsla) -> Look {
    look.ring(theme().hairline, color).ring_inset()
}

fn plate_look_of(mark: Mark) -> Look {
    let theme = theme();
    let color = Hsla::from(rgb(mark.color));
    match mark.plate {
        Plate::Solid => {
            let solid = Look::new().bg(color).text_color(white());
            ring_line(solid, black().opacity(0.1))
                .dark(|look| look.ring_color(white().opacity(0.15)))
        }
        Plate::Paper => {
            let paper = Look::new().bg(theme.card).text_color(color);
            let lighter = mix(color, white(), 0.72);
            ring_line(paper, theme.border).dark(move |look| look.text_color(lighter))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mark {
    shape: Shape,
    color: u32,
    plate: Plate,
}

fn landed_on<T: Copy>(list: &[T], hash: u32, shift: u32) -> T {
    let first = list[0];
    let picked = picked_from(list, hash, shift);
    let Some(entry) = picked else {
        return first;
    };
    *entry
}

fn plate_of(hash: u32, color: u32) -> Plate {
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

fn shapes_of(shape: Shape) -> String {
    let shapes = match shape {
        Shape::Hexagon => {
            r#"<path fill-rule="evenodd" d="M12 2.5 20.5 7.25v9.5L12 21.5l-8.5-4.75v-9.5ZM12 8l-3.5 2v4l3.5 2 3.5-2v-4Z"/>"#
        }
        Shape::Sunrise => {
            r#"<path d="M4.5 14a7.5 7.5 0 0 1 15 0Z"/><rect x="3" y="16.5" width="18" height="3" rx="1.5" opacity="0.55"/>"#
        }
        Shape::Leaf => {
            return format!(
                r#"<path d="{LEAF_OUTLINE}" opacity="0.55" transform="rotate(-28 12 21)"/><path d="{LEAF_OUTLINE}" transform="rotate(24 12 21)"/>"#
            );
        }
        Shape::Arch => r#"<path d="M4 20V12a8 8 0 0 1 16 0v8h-4.5v-8a3.5 3.5 0 0 0-7 0v8Z"/>"#,
        Shape::Pinwheel => {
            r#"<path d="M12 3.5a4.25 4.25 0 0 1 0 8.5Z"/><path d="M20.5 12a4.25 4.25 0 0 1-8.5 0Z" opacity="0.6"/><path d="M12 20.5a4.25 4.25 0 0 1 0-8.5Z"/><path d="M3.5 12a4.25 4.25 0 0 1 8.5 0Z" opacity="0.6"/>"#
        }
        Shape::Tiles => {
            r#"<rect x="3" y="3" width="8" height="8" rx="2"/><rect x="13" y="3" width="8" height="8" rx="4" opacity="0.6"/><rect x="3" y="13" width="8" height="8" rx="4" opacity="0.6"/><rect x="13" y="13" width="8" height="8" rx="2"/>"#
        }
        Shape::Orbit => {
            r#"<circle cx="12" cy="12" r="7.5" fill="none" stroke="currentColor" stroke-width="2.5"/><circle cx="18.5" cy="6" r="2.5"/>"#
        }
        Shape::Bars => {
            r#"<rect x="4" y="12" width="4" height="8" rx="2" opacity="0.5"/><rect x="10" y="8" width="4" height="12" rx="2" opacity="0.75"/><rect x="16" y="4" width="4" height="16" rx="2"/>"#
        }
        Shape::Stack => {
            r#"<rect x="3" y="4" width="18" height="4" rx="2"/><rect x="5" y="10" width="14" height="4" rx="2" opacity="0.7"/><rect x="7" y="16" width="10" height="4" rx="2" opacity="0.45"/>"#
        }
        Shape::Drop => {
            r#"<path fill-rule="evenodd" d="M12 3c4 4.8 6.5 8 6.5 11.5a6.5 6.5 0 0 1-13 0C5.5 11 8 7.8 12 3Zm0 9a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5Z"/>"#
        }
        Shape::Petals => {
            r#"<g opacity="0.8"><circle cx="12" cy="7" r="4.5"/><circle cx="12" cy="17" r="4.5"/><circle cx="7" cy="12" r="4.5"/><circle cx="17" cy="12" r="4.5"/></g>"#
        }
        Shape::Chevrons => {
            r#"<g fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"><path d="m5 6 6 6-6 6" opacity="0.55"/><path d="m12 6 6 6-6 6"/></g>"#
        }
        Shape::Quarters => {
            r#"<path d="M11 11V2a9 9 0 0 0-9 9Z"/><path d="M13 2h9a9 9 0 0 1-9 9Z" opacity="0.6"/><path d="M2 13h9a9 9 0 0 1-9 9Z" opacity="0.6"/><path d="M22 22v-9a9 9 0 0 0-9 9Z"/>"#
        }
        Shape::Peaks => {
            r#"<path d="M2 19 9 6l7 13Z"/><path d="m11 19 5.5-9 5.5 9Z" opacity="0.55"/>"#
        }
        Shape::Split => {
            r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17Z"/>"#
        }
        Shape::Waves => {
            r#"<g fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"><path d="M3 9c3-3.2 6-3.2 9 0s6 3.2 9 0"/><path d="M3 15.5c3-3.2 6-3.2 9 0s6 3.2 9 0" opacity="0.55"/></g>"#
        }
    };
    shapes.to_string()
}

fn drawing_of(shape: Shape) -> Ink {
    let shapes = shapes_of(shape);
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor">{shapes}</svg>"#
    );
    ink(drawing).size(relative(0.62))
}

fn company_mark() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
}

pub struct CompanyMark {
    key: Key,
    seed: SharedString,
    size: CompanyMarkSize,
    title: Option<SharedString>,
    look: Look,
}

component!(CompanyMark);
ndekoui_gpui::default_new!(CompanyMark);

impl CompanyMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            seed: SharedString::default(),
            size: CompanyMarkSize::default(),
            title: None,
            look: Look::new(),
        }
    }

    pub fn seed(mut self, seed: impl Into<SharedString>) -> Self {
        self.seed = seed.into();
        self
    }

    pub fn size(mut self, size: CompanyMarkSize) -> Self {
        self.size = size;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CompanyMark {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mark = mark_of(&self.seed);
        let look = cn([
            company_mark(),
            plate_look_of(mark),
            self.size.look(),
            self.look,
        ]);
        let title = self.title.filter(|title| !title.is_empty());
        div()
            .id("company-mark")
            .look(look)
            .when_some(title, |tile, title| {
                tile.role(Role::Image).aria_label(title)
            })
            .child(drawing_of(mark.shape))
    }
}
