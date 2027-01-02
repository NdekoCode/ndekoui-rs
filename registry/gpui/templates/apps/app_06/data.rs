use ndekoui_gpui::paint::mix;
use ndekoui_gpui::prelude::*;

use super::model::{Kind, Shape};

pub const PAGE_WIDTH: f64 = 640.0;

pub const PAGE_HEIGHT: f64 = 440.0;

#[derive(Clone)]
pub struct Paint {
    pub name: &'static str,
    pub color: fn() -> Hsla,
}

const fn paint(name: &'static str, color: fn() -> Hsla) -> Paint {
    Paint { name, color }
}

pub static PAINTS: [Paint; 8] = [
    paint("Ink", || theme().foreground),
    paint("Paper", || theme().card),
    paint("Mist", || mix(theme().foreground, theme().card, 0.12)),
    paint("Series one", || theme().series_1),
    paint("Series two", || theme().series_2),
    paint("Series three", || theme().series_3),
    paint("Series four", || theme().series_4),
    paint("Series five", || theme().series_5),
];

fn shape(id: u32, kind: Kind, name: &str, place: [f64; 4], paint: usize) -> Shape {
    let [x, y, width, height] = place;
    Shape {
        id,
        kind,
        name: name.to_string(),
        x,
        y,
        width,
        height,
        paint,
        opacity: 100.0,
        radius: 0.0,
        text: String::new(),
        is_hidden: false,
        is_locked: false,
    }
}

fn words(id: u32, name: &str, text: &str, place: [f64; 4]) -> Shape {
    Shape {
        text: text.to_string(),
        ..shape(id, Kind::Text, name, place, 0)
    }
}

pub fn first_shapes() -> Vec<Shape> {
    vec![
        Shape {
            is_locked: true,
            ..shape(1, Kind::Rectangle, "Backdrop", [0.0, 0.0, 640.0, 440.0], 2)
        },
        shape(2, Kind::Ellipse, "Sun", [388.0, 56.0, 176.0, 176.0], 4),
        shape(
            3,
            Kind::Triangle,
            "Far hill",
            [236.0, 176.0, 380.0, 200.0],
            5,
        ),
        shape(
            4,
            Kind::Triangle,
            "Near hill",
            [72.0, 220.0, 340.0, 156.0],
            3,
        ),
        Shape {
            radius: 12.0,
            ..shape(
                5,
                Kind::Rectangle,
                "Caption card",
                [40.0, 324.0, 360.0, 84.0],
                1,
            )
        },
        words(6, "Headline", "Valley walk", [40.0, 48.0, 280.0, 52.0]),
        words(
            7,
            "Caption",
            "Saturday, 9 am, from the old mill",
            [60.0, 354.0, 320.0, 20.0],
        ),
    ]
}
