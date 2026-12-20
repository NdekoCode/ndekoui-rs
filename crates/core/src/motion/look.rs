//! How an element looks at one moment, as the variants of motion give it,
//! for elements that move from one look to another with CSS transitions:
//! the letters of a text that enter one after the other. A look moves more
//! than a `Target` does, such as a rotation or a color, and each of its
//! numbers may be worked out as the page runs.

use crate::js::js_number;

use super::transition::{Transition, transition_declarations};

const TRANSFORM: &str = "transform";
/// What motion writes for a transform whose functions all rest.
const NO_TRANSFORM: &str = "none";
const SEPARATOR: &str = ";";
const RESTING_SCALE: f64 = 1.0;

/// The look of an element. A property left at `None` keeps its value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub opacity: Option<f64>,
    /// motion's `filter`, such as `blur(4px)`.
    pub filter: Option<&'static str>,
    /// motion's `color`, such as `var(--foreground)`.
    pub color: Option<&'static str>,
    /// A horizontal offset in pixels, as motion's `x`.
    pub x: Option<f64>,
    /// A vertical offset in pixels, as motion's `y`.
    pub y: Option<f64>,
    /// A size factor, as motion's `scale`.
    pub scale: Option<f64>,
    /// A turn in degrees, as motion's `rotate`.
    pub rotate: Option<f64>,
    /// A turn around the horizontal axis in degrees, as motion's `rotateX`.
    pub rotate_x: Option<f64>,
}

impl Look {
    /// No property: a look starts from it with `..Look::NONE`.
    pub const NONE: Self = Self {
        opacity: None,
        filter: None,
        color: None,
        x: None,
        y: None,
        scale: None,
        rotate: None,
        rotate_x: None,
    };

    /// The look as an inline style, as motion's server render writes it:
    /// `opacity:0;transform:translateY(20px)`.
    pub fn style(&self) -> String {
        let declarations = self.declarations();
        let parts = written(&declarations);
        parts.join(SEPARATOR)
    }

    /// The look as an inline style, with the transition that moves the
    /// element to it, `delay` seconds late. Under reduced motion the
    /// transform lands at once and the rest still moves, as with motion's
    /// `reducedMotion='always'`.
    pub fn moving_style(
        &self,
        transition: &Transition,
        delay: f64,
        should_reduce_motion: bool,
    ) -> String {
        let declarations = self.declarations();
        let mut parts = written(&declarations);
        let mut moving = Vec::new();
        for (property, _) in &declarations {
            let is_transform = *property == TRANSFORM;
            let lands_at_once = is_transform && should_reduce_motion;
            if !lands_at_once {
                moving.push(*property);
            }
        }
        let has_moves = !moving.is_empty();
        if has_moves {
            let transitions = transition_declarations(&moving, transition, delay);
            parts.extend(transitions);
        }
        parts.join(SEPARATOR)
    }

    /// Each property the look sets with its CSS value, the transform last.
    fn declarations(&self) -> Vec<(&'static str, String)> {
        let mut declarations = Vec::new();
        if let Some(opacity) = self.opacity {
            declarations.push(("opacity", js_number(opacity)));
        }
        if let Some(filter) = self.filter {
            declarations.push(("filter", filter.to_string()));
        }
        if let Some(color) = self.color {
            declarations.push(("color", color.to_string()));
        }
        if let Some(transform) = self.transform() {
            declarations.push((TRANSFORM, transform));
        }
        declarations
    }

    /// The transform its offsets, scale and turns make, in motion's order.
    /// A function at rest is left out, and `none` stands for them all.
    fn transform(&self) -> Option<String> {
        let functions = [
            ("translateX", self.x, 0.0, "px"),
            ("translateY", self.y, 0.0, "px"),
            ("scale", self.scale, RESTING_SCALE, ""),
            ("rotate", self.rotate, 0.0, "deg"),
            ("rotateX", self.rotate_x, 0.0, "deg"),
        ];
        let mut is_set = false;
        let mut parts = Vec::new();
        for (name, value, resting, unit) in functions {
            let Some(value) = value else {
                continue;
            };
            is_set = true;
            if value == resting {
                continue;
            }
            let number = js_number(value);
            parts.push(format!("{name}({number}{unit})"));
        }
        if !is_set {
            return None;
        }
        if parts.is_empty() {
            return Some(NO_TRANSFORM.to_string());
        }
        Some(parts.join(" "))
    }
}

fn written(declarations: &[(&'static str, String)]) -> Vec<String> {
    let mut parts = Vec::new();
    for (property, value) in declarations {
        parts.push(format!("{property}:{value}"));
    }
    parts
}
