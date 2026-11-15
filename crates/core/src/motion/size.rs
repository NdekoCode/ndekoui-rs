//! A box whose sides follow the size of its content, as ndekoui's
//! `AnimatedSize` animates motion's `height` and `width` to the border box
//! of its content. `size_style` gives the box's inline style, and each
//! flavour measures the content.

use super::transition::{Transition, transition_declarations};
use crate::js::js_number;

const HEIGHT: &str = "height";
const WIDTH: &str = "width";
const AUTO: &str = "auto";
/// What separates the declarations of an inline style.
const DECLARATION_SEPARATOR: &str = ";";
/// The box starts to follow its content at once.
const NO_DELAY: f64 = 0.0;

/// Which sides of the box follow its content, as `AnimatedSize`'s `axis`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SizeAxis {
    #[default]
    Height,
    Width,
    Both,
}

impl SizeAxis {
    /// Whether the box's height follows its content.
    pub fn moves_height(self) -> bool {
        self != Self::Width
    }

    /// Whether the box's width follows its content.
    pub fn moves_width(self) -> bool {
        self != Self::Height
    }
}

/// The border box of the content, as a `ResizeObserver` reads it: its
/// inline size as the width and its block size as the height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredSize {
    pub width: f64,
    pub height: f64,
}

/// The box's inline style, as motion writes `AnimatedSize`'s. Until the
/// content is measured, both sides are `auto`, as motion's server render
/// writes them. Then each side `axis` moves takes the content's size, with
/// `transition`, and the other side keeps `auto`, as motion keeps it.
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

/// motion's server render of `{ height: 'auto', width: 'auto' }`.
fn unmeasured_style() -> String {
    format!("{HEIGHT}:{AUTO}{DECLARATION_SEPARATOR}{WIDTH}:{AUTO}")
}

/// A side's value: the content's pixels when the side moves, `auto` when
/// it does not.
fn side_value(moves: bool, pixels: f64) -> String {
    if !moves {
        return AUTO.to_string();
    }
    let number = js_number(pixels);
    format!("{number}px")
}
