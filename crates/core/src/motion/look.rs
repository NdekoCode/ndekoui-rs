use crate::js::js_number;

use super::transition::{Transition, transition_declarations};

const TRANSFORM: &str = "transform";
const NO_TRANSFORM: &str = "none";
const SEPARATOR: &str = ";";
const RESTING_SCALE: f64 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub opacity: Option<f64>,
    pub filter: Option<&'static str>,
    pub color: Option<&'static str>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub scale: Option<f64>,
    pub rotate: Option<f64>,
    pub rotate_x: Option<f64>,
}

impl Look {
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

    pub fn style(&self) -> String {
        let declarations = self.declarations();
        let parts = written(&declarations);
        parts.join(SEPARATOR)
    }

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
