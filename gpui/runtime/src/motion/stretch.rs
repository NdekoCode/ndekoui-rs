use gpui::{Bounds, Pixels, Point, Size, Styled};

use crate::look::Look;

/// Draws an element at another size while the layout around it keeps the room of its own size.
pub(super) fn stretched(natural: Size<Pixels>, drawn: Size<Pixels>) -> Look {
    let spare_width = natural.width - drawn.width;
    let spare_height = natural.height - drawn.height;
    Look::new()
        .w(drawn.width)
        .h(drawn.height)
        .mr(spare_width)
        .mb(spare_height)
}

/// How far to draw `placed` from its place so that its centre is the centre of `wanted`.
pub(super) fn centred(wanted: Bounds<Pixels>, placed: Bounds<Pixels>) -> Point<Pixels> {
    wanted.center() - placed.center()
}
