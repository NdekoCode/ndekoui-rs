use leptos::prelude::*;

use super::data::PAINTS;
use super::model::{Kind, Shape};

const BASELINE: f64 = 0.8;

fn style_of(shape: &Shape) -> String {
    let paint = PAINTS[shape.paint].value;
    let opacity = shape.opacity / 100.0;
    format!("fill:{paint};opacity:{opacity}")
}

pub fn shape_view(shape: Shape) -> AnyView {
    let style = style_of(&shape);
    let (x, y) = (shape.x, shape.y);
    let (width, height) = (shape.width, shape.height);
    match shape.kind {
        Kind::Rectangle => view! {
            <rect
                x=x.to_string()
                y=y.to_string()
                width=width.to_string()
                height=height.to_string()
                rx=shape.radius.to_string()
                style=style
            ></rect>
        }
        .into_any(),
        Kind::Ellipse => {
            let across = width / 2.0;
            let down = height / 2.0;
            view! {
                <ellipse
                    cx=(x + across).to_string()
                    cy=(y + down).to_string()
                    rx=across.to_string()
                    ry=down.to_string()
                    style=style
                ></ellipse>
            }
            .into_any()
        }
        Kind::Triangle => {
            view! { <polygon points=shape.points() style=style></polygon> }.into_any()
        }
        Kind::Text => {
            let baseline = y + height * BASELINE;
            view! {
                <rect
                    x=x.to_string()
                    y=y.to_string()
                    width=width.to_string()
                    height=height.to_string()
                    style="fill:transparent"
                ></rect>
                <text
                    x=x.to_string()
                    y=baseline.to_string()
                    class="font-semibold select-none"
                    style=format!("{style};font-size:{height}px")
                >
                    {shape.text}
                </text>
            }
            .into_any()
        }
    }
}
