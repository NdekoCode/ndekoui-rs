use gpui::prelude::*;
use gpui::{App, Bounds, Pixels, Window, canvas, px};

/// An element over its parent that draws nothing and reports the box of the parent on each draw.
pub(crate) fn probe(
    measure: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(measure, |_, (), _, _| {}).absolute().inset(px(0.0))
}
