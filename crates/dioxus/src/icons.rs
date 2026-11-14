//! Icons drawn from the free set of Hugeicons, under the names ndekoui uses:
//! `CheckIcon` draws Hugeicons' `Tick02Icon`, as it does in ndekoui.
//!
//! ```ignore
//! use ndekoui_dioxus::icons::CheckIcon;
//!
//! rsx! { CheckIcon { class: "size-4" } }
//! ```

mod generated;

use dioxus::prelude::*;

pub use generated::*;

const DEFAULT_STROKE_WIDTH: f64 = 1.75;
const DEFAULT_SIZE: f64 = 24.0;
const DEFAULT_FILL: &str = "none";

/// The props every icon takes. `IconProps::default()` draws the icon as
/// ndekoui does, for an icon called directly from a list.
#[derive(Props, Clone, PartialEq, Default)]
pub struct IconProps {
    /// Classes for the `<svg>`, such as `size-4`.
    #[props(into)]
    pub class: Option<String>,

    /// The width of every stroke, 1.75 when unset.
    pub stroke_width: Option<f64>,

    /// The width and height in pixels, 24 when unset.
    pub size: Option<f64>,

    /// The fill of the `<svg>`, `none` when unset.
    #[props(into)]
    pub fill: Option<String>,

    /// Other attributes for the `<svg>`, such as `style`.
    #[props(extends = SvgAttributes)]
    pub attributes: Vec<Attribute>,
}

/// An icon component, to keep icons in lists.
pub type Icon = fn(IconProps) -> Element;

/// Draws the `<svg>` around a glyph, with the attributes Hugeicons' React
/// component writes, in the same order.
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
