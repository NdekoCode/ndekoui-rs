//! Leaving elements popped out of the flow, as motion's `AnimatePresence
//! mode='popLayout'` pops them: a flavour measures the element where it
//! stands before the page changes, and `PopBox` pins it there with
//! `position: absolute`, so the elements after it take its place at once
//! while it leaves. The pin keeps motion's default anchors: the left side
//! (the right one in a right-to-left page) and the top.

use super::transition::js_number;

/// What separates the declarations of an inline style.
const DECLARATION_SEPARATOR: &str = ";";

/// A position on screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// What a flavour measures on a leaving element before the page changes,
/// as motion 14.9.1's `PopChild` measures it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopMeasure {
    /// The element's computed `width`, which is not a number for an inline
    /// element.
    pub width: f64,
    /// The element's computed `height`.
    pub height: f64,
    /// `offsetTop`.
    pub top: f64,
    /// `offsetLeft`.
    pub left: f64,
    /// The `offsetWidth` of its offset parent, or 0 without one.
    pub parent_width: f64,
    /// The `offsetHeight` of its offset parent, or 0 without one.
    pub parent_height: f64,
    /// Whether its computed `direction` is `rtl`.
    pub is_rtl: bool,
    /// Its position in the space it scrolls in, as motion's `measurePoint`
    /// gives it.
    pub point: Point,
}

/// Where a leaving element is pinned, in its offset parent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopBox {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub is_rtl: bool,
    /// Where the element stood when it was measured.
    pub point: Point,
}

impl PopBox {
    /// The pin of a measured element, or `None` when it has no size to
    /// keep: motion then leaves it in the flow, as an inline element.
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

    /// The box once the page has changed, given where the element stands
    /// now. When popping it moved its offset parent, the box moves back by
    /// as much, so the element stays where it stood on screen.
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

    /// The declarations that pin the element, as motion's pop rule writes
    /// them, `!important` included.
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

    /// The side the element keeps: the left one, or the right one in a
    /// right-to-left page.
    fn across(&self) -> String {
        if self.is_rtl {
            let right = js_number(self.right);
            return format!("right:{right}");
        }
        let left = js_number(self.left);
        format!("left:{left}")
    }
}

/// An element's inline `style`, followed by the declarations of its pin
/// while it has one.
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

/// A size worth keeping, as JavaScript reads `width` in `!width`: neither 0
/// nor a computed `auto`.
fn is_size(value: f64) -> bool {
    let is_zero = value == 0.0;
    let is_unknown = value.is_nan();
    let is_empty = is_zero || is_unknown;
    !is_empty
}

/// A move of nothing, as JavaScript reads `dx` in `!dx`.
fn is_still(distance: f64) -> bool {
    let is_zero = distance == 0.0;
    let is_unknown = distance.is_nan();
    is_zero || is_unknown
}
