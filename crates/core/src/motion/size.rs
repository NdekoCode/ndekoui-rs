use super::transition::{Transition, transition_declarations};
use crate::js::js_number;

const HEIGHT: &str = "height";
const WIDTH: &str = "width";
const AUTO: &str = "auto";
const DECLARATION_SEPARATOR: &str = ";";
const NO_DELAY: f64 = 0.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SizeAxis {
    #[default]
    Height,
    Width,
    Both,
}

impl SizeAxis {
    pub fn moves_height(self) -> bool {
        self != Self::Width
    }

    pub fn moves_width(self) -> bool {
        self != Self::Height
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredSize {
    pub width: f64,
    pub height: f64,
}

pub fn size_style(axis: SizeAxis, size: Option<MeasuredSize>, transition: &Transition) -> String {
    let Some(size) = size else {
        return unmeasured_style();
    };
    let moves_height = axis.moves_height();
    let moves_width = axis.moves_width();
    let height = side_value(moves_height, size.height);
    let width = side_value(moves_width, size.width);
    let mut moving = Vec::new();
    if moves_height {
        moving.push(HEIGHT);
    }
    if moves_width {
        moving.push(WIDTH);
    }
    let height_declaration = format!("{HEIGHT}:{height}");
    let width_declaration = format!("{WIDTH}:{width}");
    let mut declarations = vec![height_declaration, width_declaration];
    let transitions = transition_declarations(&moving, transition, NO_DELAY);
    declarations.extend(transitions);
    declarations.join(DECLARATION_SEPARATOR)
}

fn unmeasured_style() -> String {
    format!("{HEIGHT}:{AUTO}{DECLARATION_SEPARATOR}{WIDTH}:{AUTO}")
}

fn side_value(moves: bool, pixels: f64) -> String {
    if !moves {
        return AUTO.to_string();
    }
    let number = js_number(pixels);
    format!("{number}px")
}
