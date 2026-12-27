use dioxus::prelude::*;

use super::data::PAINTS;
use super::model::{Kind, Shape};

const BASELINE: f64 = 0.8;

fn style_of(shape: &Shape) -> String {
    let paint = PAINTS[shape.paint].value;
    let opacity = shape.opacity / 100.0;
    format!("fill:{paint};opacity:{opacity}")
}

#[component]
pub fn ShapeView(shape: Shape) -> Element {
    let style = style_of(&shape);
    let (x, y) = (shape.x, shape.y);
    let (width, height) = (shape.width, shape.height);
    match shape.kind {
        Kind::Rectangle => rsx! {
            rect {
                x: "{x}",
                y: "{y}",
                width: "{width}",
                height: "{height}",
                rx: "{shape.radius}",
                style,
            }
        },
        Kind::Ellipse => rsx! {
            ellipse {
                cx: "{x + width / 2.0}",
                cy: "{y + height / 2.0}",
                rx: "{width / 2.0}",
                ry: "{height / 2.0}",
                style,
            }
        },
        Kind::Triangle => rsx! {
            polygon { points: shape.points(), style }
        },
        Kind::Text => rsx! {
            rect {
                x: "{x}",
                y: "{y}",
                width: "{width}",
                height: "{height}",
                style: "fill:transparent",
            }
            text {
                x: "{x}",
                y: "{y + height * BASELINE}",
                class: "font-semibold select-none",
                style: "{style};font-size:{height}px",
                "{shape.text}"
            }
        },
    }
}
