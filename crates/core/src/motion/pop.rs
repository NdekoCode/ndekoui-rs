use crate::js::js_number;

const DECLARATION_SEPARATOR: &str = ";";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopMeasure {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub left: f64,
    pub parent_width: f64,
    pub parent_height: f64,
    pub is_rtl: bool,
    pub point: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopBox {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub is_rtl: bool,
    pub point: Point,
}

impl PopBox {
    pub fn of(measure: PopMeasure) -> Option<Self> {
        let has_width = is_size(measure.width);
        let has_height = is_size(measure.height);
        let has_size = has_width && has_height;
        if !has_size {
            return None;
        }
        let right = measure.parent_width - measure.width - measure.left;
        let bottom = measure.parent_height - measure.height - measure.top;
        let pin = Self {
            width: measure.width,
            height: measure.height,
            top: measure.top,
            left: measure.left,
            right,
            bottom,
            is_rtl: measure.is_rtl,
            point: measure.point,
        };
        Some(pin)
    }

    pub fn moved_back(self, point: Point) -> Self {
        let dx = self.point.x - point.x;
        let dy = self.point.y - point.y;
        let is_still_across = is_still(dx);
        let is_still_down = is_still(dy);
        let has_stayed = is_still_across && is_still_down;
        if has_stayed {
            return self;
        }
        Self {
            left: self.left + dx,
            right: self.right - dx,
            top: self.top + dy,
            bottom: self.bottom - dy,
            ..self
        }
    }

    pub fn style(&self) -> String {
        let width = js_number(self.width);
        let height = js_number(self.height);
        let across = self.across();
        let top = js_number(self.top);
        let declarations = [
            "position:absolute!important".to_string(),
            format!("width:{width}px!important"),
            format!("height:{height}px!important"),
            format!("{across}px!important"),
            format!("top:{top}px!important"),
        ];
        declarations.join(DECLARATION_SEPARATOR)
    }

    fn across(&self) -> String {
        if self.is_rtl {
            let right = js_number(self.right);
            return format!("right:{right}");
        }
        let left = js_number(self.left);
        format!("left:{left}")
    }
}

pub fn with_pin(style: String, pin: Option<&PopBox>) -> String {
    let Some(pin) = pin else {
        return style;
    };
    let pinned = pin.style();
    let has_look = !style.is_empty();
    if !has_look {
        return pinned;
    }
    format!("{style}{DECLARATION_SEPARATOR}{pinned}")
}

fn is_size(value: f64) -> bool {
    let is_zero = value == 0.0;
    let is_unknown = value.is_nan();
    let is_empty = is_zero || is_unknown;
    !is_empty
}

fn is_still(distance: f64) -> bool {
    let is_zero = distance == 0.0;
    let is_unknown = distance.is_nan();
    is_zero || is_unknown
}
