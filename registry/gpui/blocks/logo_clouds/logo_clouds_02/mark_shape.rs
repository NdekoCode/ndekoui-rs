use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;

use super::data::ShapeId;

fn shape_of(shape: ShapeId) -> Shapes {
    match shape {
        ShapeId::Leaf => Shapes::new().shapes(leaf_shape()),
        ShapeId::Wave => Shapes::new().shapes(wave_shape()),
        ShapeId::Bolt => Shapes::new().shapes(bolt_shape()),
        ShapeId::Ring => Shapes::new().shapes(ring_shape()),
        ShapeId::Quarter => Shapes::new().shapes(quarter_shape()),
        ShapeId::Diamond => Shapes::new().shapes(diamond_shape()),
    }
}

fn leaf_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("M4 20C4 10 10 4 20 4c0 10-6 16-16 16Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::path("M6 18 15 9")
                .look(cn([
                    Look::new().stroke_width(px(1.75)),
                    Look::new().stroke(theme().background),
                ]))
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round"),
        )
}

fn wave_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("M2 9c3.33-3 6.67-3 10 0s6.67 3 10 0")
                .look(cn([
                    Look::new().stroke_width(px(2.5)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round"),
        )
        .shape(
            paint::path("M2 16c3.33-3 6.67-3 10 0s6.67 3 10 0")
                .look(cn([
                    Look::new().stroke_width(px(2.5)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round"),
        )
}

fn bolt_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::rect(0.0, 0.0, 24.0, 24.0, 6.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::path("M13.5 4 7 13.5h4.5L10.5 20 17 10.5h-4.5Z")
                .look(Look::new().fill(theme().background)),
        )
}

fn ring_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("M12 4a8 8 0 1 1-8 8")
                .look(cn([
                    Look::new().stroke_width(px(3.0)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round"),
        )
        .shape(
            paint::circle(5.5, 5.5, 2.5)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn quarter_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("M3 21V3a18 18 0 0 1 18 18Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::circle(18.0, 6.0, 3.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn diamond_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("m12 3 9 9-9 9-9-9Z")
                .look(cn([
                    Look::new().stroke_width(px(2.0)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("fill", "none")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("m12 8 4 4-4 4-4-4Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

pub struct MarkShape {
    key: Key,
    shape: ShapeId,
}

component!(MarkShape);

#[allow(dead_code)]
impl MarkShape {
    #[track_caller]
    pub fn new(shape: ShapeId) -> Self {
        Self {
            key: Key::here(),
            shape,
        }
    }
}

impl RenderOnce for MarkShape {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shape, .. } = self;

        paint::vector(24.0, 24.0)
            .look(Look::new().size_5().flex_shrink_0())
            .data("aria-hidden", true)
            .shapes(shape_of(shape))
    }
}
