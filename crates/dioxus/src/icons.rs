mod generated;
mod native;

use dioxus::prelude::*;

pub use generated::*;
pub use native::*;

const DEFAULT_STROKE_WIDTH: f64 = 1.75;
const DEFAULT_SIZE: f64 = 24.0;
const DEFAULT_FILL: &str = "none";

#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {
    #[props(into)]
    pub class: Option<String>,

    pub stroke_width: Option<f64>,

    pub size: Option<f64>,

    #[props(into)]
    pub fill: Option<String>,

    #[props(extends = SvgAttributes)]
    pub attributes: Vec<Attribute>,
}

pub type Icon = fn(IconProps) -> Element;

fn draw(props: IconProps, glyph: fn(&str) -> Element) -> Element {
    let stroke_width = props.stroke_width.unwrap_or(DEFAULT_STROKE_WIDTH);
    let width = stroke_width.to_string();
    let side = props.size.unwrap_or(DEFAULT_SIZE);
    let fill = props.fill.unwrap_or_else(|| DEFAULT_FILL.to_string());
    let class = props.class.unwrap_or_default();
    let children = glyph(&width);

    rsx! {
        svg {
            "xmlns": "http://www.w3.org/2000/svg",
            "width": "{side}",
            "height": "{side}",
            "viewBox": "0 0 24 24",
            "fill": "{fill}",
            "color": "currentColor",
            class: "{class}",
            "stroke-width": "{width}",
            "stroke": "currentColor",
            "aria-hidden": "true",
            ..props.attributes,
            {children}
        }
    }
}
