use super::placement::{Align, PhysicalSide, Placement, Side};
use crate::js::{js_number, js_round};

const WILL_CHANGE_RATIO: f64 = 1.5;

macro_rules! unplaced_place {
    () => {
        "position: fixed; top: 0px; left: 0px; --available-width: 100vw; --available-height: 100vh;"
    };
}

pub const UNPLACED_POSITIONER_STYLE: &str = concat!(unplaced_place!(), " opacity: 0;");

pub const UNPLACED_POSITIONER_PLACE: &str = unplaced_place!();

pub const UNPLACED_POSITIONER_OPACITY: &str = "0";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PositionerVars {
    pub available_width: f64,
    pub available_height: f64,
    pub anchor_width: f64,
    pub anchor_height: f64,
}

impl PositionerVars {
    pub fn properties(&self) -> [(&'static str, String); 4] {
        [
            ("--available-width", pixels(self.available_width)),
            ("--available-height", pixels(self.available_height)),
            ("--anchor-width", pixels(self.anchor_width)),
            ("--anchor-height", pixels(self.anchor_height)),
        ]
    }

    pub fn declarations(&self) -> String {
        let properties = self.properties();
        let declarations: Vec<String> = properties
            .iter()
            .map(|(name, value)| format!("{name}: {value};"))
            .collect();
        declarations.join(" ")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrowPosition {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub center_offset: f64,
}

impl ArrowPosition {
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

    pub fn top(&self) -> Option<String> {
        self.y.map(pixels)
    }

    pub fn left(&self) -> Option<String> {
        self.x.map(pixels)
    }

    pub fn is_uncentered(&self) -> bool {
        self.center_offset != 0.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdaptiveSides {
    pub horizontal: PhysicalSide,
    pub vertical: PhysicalSide,
}

pub(super) const DEFAULT_ADAPTIVE_SIDES: AdaptiveSides = AdaptiveSides {
    horizontal: PhysicalSide::Left,
    vertical: PhysicalSide::Top,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub placement: Placement,
    pub side: Side,
    pub align: Align,
    pub vars: PositionerVars,
    pub transform_origin: String,
    pub arrow: ArrowPosition,
    pub anchor_hidden: bool,
    pub adaptive: Option<AdaptiveSides>,
    pub device_pixel_ratio: f64,
}

impl Position {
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

    fn held_declarations(&self, sides: AdaptiveSides) -> String {
        let horizontal = sides.horizontal.as_str();
        let vertical = sides.vertical.as_str();
        let x = pixels(self.x);
        let y = pixels(self.y);
        format!("{horizontal}: {x}; {vertical}: {y};")
    }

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

fn snap(length: f64, ratio: f64) -> f64 {
    let scaled = length * ratio;
    let rounded = js_round(scaled);
    rounded / ratio
}

fn pixels(length: f64) -> String {
    let number = js_number(length);
    format!("{number}px")
}
