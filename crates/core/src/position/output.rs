//! Where the popup goes, and the inline styles Base UI's positioner and
//! arrow draw it with.

use super::placement::{Align, PhysicalSide, Placement, Side};
use crate::js::{js_number, js_round};

/// Base UI's `will-change: transform` starts from this pixel ratio.
const WILL_CHANGE_RATIO: f64 = 1.5;

/// Where Base UI draws the positioner before its first placement.
macro_rules! unplaced_place {
    () => {
        "position: fixed; top: 0px; left: 0px; --available-width: 100vw; --available-height: 100vh;"
    };
}

/// The positioner's inline style before its first placement: Base UI
/// draws it fixed at the top left corner, see-through.
pub const UNPLACED_POSITIONER_STYLE: &str = concat!(unplaced_place!(), " opacity: 0;");

/// [`UNPLACED_POSITIONER_STYLE`] without its `opacity`, for a renderer that
/// sets the opacity on its own.
pub const UNPLACED_POSITIONER_PLACE: &str = unplaced_place!();

/// The positioner's opacity before its first placement.
pub const UNPLACED_POSITIONER_OPACITY: &str = "0";

/// The variables Base UI's positioner sets on itself while it places the
/// popup.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PositionerVars {
    /// `--available-width`: the room the popup has across.
    pub available_width: f64,
    /// `--available-height`: the room the popup has down.
    pub available_height: f64,
    /// `--anchor-width`: the anchor's width, snapped to device pixels.
    pub anchor_width: f64,
    /// `--anchor-height`: the anchor's height, snapped to device pixels.
    pub anchor_height: f64,
}

impl PositionerVars {
    /// Each variable with its value, to set one by one.
    pub fn properties(&self) -> [(&'static str, String); 4] {
        [
            ("--available-width", pixels(self.available_width)),
            ("--available-height", pixels(self.available_height)),
            ("--anchor-width", pixels(self.anchor_width)),
            ("--anchor-height", pixels(self.anchor_height)),
        ]
    }

    /// The variables as CSS declarations.
    pub fn declarations(&self) -> String {
        let properties = self.properties();
        let declarations: Vec<String> = properties
            .iter()
            .map(|(name, value)| format!("{name}: {value};"))
            .collect();
        declarations.join(" ")
    }
}

/// Where the arrow goes along the popup's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrowPosition {
    /// Its left edge, for a popup above or below the anchor.
    pub x: Option<f64>,
    /// Its top edge, for a popup beside the anchor.
    pub y: Option<f64>,
    /// How far it sits from the popup's centre.
    pub center_offset: f64,
}

impl ArrowPosition {
    /// The arrow's inline style, as Base UI writes it.
    pub fn style(&self) -> String {
        let mut style = String::from("position: absolute;");
        if let Some(top) = self.top() {
            style.push_str(&format!(" top: {top};"));
        }
        if let Some(left) = self.left() {
            style.push_str(&format!(" left: {left};"));
        }
        style
    }

    /// The arrow's `top`, for a popup beside the anchor.
    pub fn top(&self) -> Option<String> {
        self.y.map(pixels)
    }

    /// The arrow's `left`, for a popup above or below the anchor.
    pub fn left(&self) -> Option<String> {
        self.x.map(pixels)
    }

    /// Whether the arrow sits off the popup's centre: Base UI's
    /// `data-uncentered`.
    pub fn is_uncentered(&self) -> bool {
        self.center_offset != 0.0
    }
}

/// The sides a positioner with adaptive origin is held by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdaptiveSides {
    /// `left`, or `right` for a popup on the anchor's left.
    pub horizontal: PhysicalSide,
    /// `top`, or `bottom` for a popup above the anchor.
    pub vertical: PhysicalSide,
}

/// Held by the top left corner, as without adaptive origin.
pub(super) const DEFAULT_ADAPTIVE_SIDES: AdaptiveSides = AdaptiveSides {
    horizontal: PhysicalSide::Left,
    vertical: PhysicalSide::Top,
};

/// Where the popup goes, and everything Base UI's positioner shows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    /// The positioner's distance from the left of its offset parent, or
    /// from the right when adaptive origin holds it by the right.
    pub x: f64,
    /// The positioner's distance from the top of its offset parent, or
    /// from the bottom when adaptive origin holds it by the bottom.
    pub y: f64,
    /// The side and alignment the popup ended up with.
    pub placement: Placement,
    /// The side as Base UI reports it in `data-side`.
    pub side: Side,
    /// The alignment as Base UI reports it in `data-align`.
    pub align: Align,
    /// The variables the positioner carries.
    pub vars: PositionerVars,
    /// `--transform-origin`: the point the popup grows from, on the anchor.
    pub transform_origin: String,
    pub arrow: ArrowPosition,
    /// Whether the anchor is out of view: Base UI's `data-anchor-hidden`.
    pub anchor_hidden: bool,
    /// The sides holding the positioner, with adaptive origin.
    pub adaptive: Option<AdaptiveSides>,
    /// The page's `devicePixelRatio`, which the transform snaps to.
    pub device_pixel_ratio: f64,
}

impl Position {
    /// The positioner's inline style once placed: Base UI's position, the
    /// variables, and the transform origin.
    pub fn positioner_style(&self) -> String {
        let place = self.place_declarations();
        let vars = self.vars.declarations();
        let origin = &self.transform_origin;
        format!("position: absolute; {place} {vars} --transform-origin: {origin};")
    }

    fn place_declarations(&self) -> String {
        if let Some(sides) = self.adaptive {
            return self.held_declarations(sides);
        }
        self.moved_declarations()
    }

    /// Held by two sides of the offset parent, adaptive origin's way.
    fn held_declarations(&self, sides: AdaptiveSides) -> String {
        let horizontal = sides.horizontal.as_str();
        let vertical = sides.vertical.as_str();
        let x = pixels(self.x);
        let y = pixels(self.y);
        format!("{horizontal}: {x}; {vertical}: {y};")
    }

    /// Moved from the top left corner, snapped to device pixels.
    fn moved_declarations(&self) -> String {
        let ratio = self.device_pixel_ratio;
        let x = snap(self.x, ratio);
        let y = snap(self.y, ratio);
        let across = js_number(x);
        let down = js_number(y);
        let transform = format!("left: 0px; top: 0px; transform: translate({across}px, {down}px);");
        let needs_layer = ratio >= WILL_CHANGE_RATIO;
        if needs_layer {
            return format!("{transform} will-change: transform;");
        }
        transform
    }
}

/// A length snapped to device pixels, as floating-ui's `roundByDPR`.
fn snap(length: f64, ratio: f64) -> f64 {
    let scaled = length * ratio;
    let rounded = js_round(scaled);
    rounded / ratio
}

fn pixels(length: f64) -> String {
    let number = js_number(length);
    format!("{number}px")
}
