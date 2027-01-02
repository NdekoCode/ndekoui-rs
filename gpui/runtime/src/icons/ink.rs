use std::hash::{DefaultHasher, Hash, Hasher};

use gpui::{
    Bounds, Canvas, Pixels, SharedString, Styled, TransformationMatrix, Window, canvas, px,
    radians, size,
};

use crate::look::env;

pub type Ink = Canvas<()>;

/// The name the drawing is kept under, once GPUI has drawn it.
fn name_of(text: &str) -> SharedString {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let hash = hasher.finish();
    SharedString::from(format!("ndekoui-ink-{hash:x}"))
}

/// The scales and turns of the elements above, as GPUI applies them to a drawing.
fn movement_of(bounds: Bounds<Pixels>, window: &Window) -> TransformationMatrix {
    let map = env::map();
    if map.is_same() {
        return TransformationMatrix::unit();
    }
    let scale_factor = window.scale_factor();
    let center = bounds.center();
    let turn = map.degrees().to_radians();
    TransformationMatrix::unit()
        .translate(map.apply(center).scale(scale_factor))
        .rotate(radians(turn))
        .scale(map.scale())
        .translate(center.scale(-scale_factor))
}

/// Fills its box with SVG text, in one colour: the colour of the text around
/// it. Only how solid each part is counts, so parts can be lighter than others.
pub fn ink(text: impl Into<SharedString>) -> Ink {
    drawn(text.into(), |bounds| bounds)
}

/// The same for a square drawing: in a box that is not square it stays whole, in the middle.
pub(super) fn square_ink(text: impl Into<SharedString>) -> Ink {
    drawn(text.into(), square_in)
}

fn square_in(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let side = bounds.size.width.min(bounds.size.height);
    Bounds::centered_at(bounds.center(), size(side, side))
}

fn drawn(text: SharedString, place: fn(Bounds<Pixels>) -> Bounds<Pixels>) -> Ink {
    let ink = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let is_empty = bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0);
            if is_empty {
                return;
            }
            let bounds = place(bounds);
            let color = window.text_style().color;
            let movement = movement_of(bounds, window);
            let name = name_of(&text);
            let drawing = Some(text.as_bytes());
            let painted = window.paint_svg(bounds, name, drawing, movement, color, cx);
            debug_assert!(painted.is_ok());
        },
    );
    ink.size_full()
}
