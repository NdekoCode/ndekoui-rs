use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;

use super::data::ShapeId;

fn shape_of(shape: ShapeId) -> Shapes {
    match shape {
        ShapeId::Orbit => Shapes::new().shapes(orbit_shape()),
        ShapeId::Peaks => Shapes::new().shapes(peaks_shape()),
        ShapeId::Stack => Shapes::new().shapes(stack_shape()),
        ShapeId::Petals => Shapes::new().shapes(petals_shape()),
        ShapeId::Arch => Shapes::new().shapes(arch_shape()),
        ShapeId::Hexagon => Shapes::new().shapes(hexagon_shape()),
        ShapeId::Split => Shapes::new().shapes(split_shape()),
        ShapeId::Tiles => Shapes::new().shapes(tiles_shape()),
    }
}

fn orbit_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::circle(12.0, 12.0, 7.5)
                .look(cn([
                    Look::new().stroke_width(px(2.5)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("fill", "none"),
        )
        .shape(
            paint::circle(18.5, 6.0, 2.5)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn peaks_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("M2 19 9 6l7 13Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::path("m11 19 5.5-9 5.5 9Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn stack_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::rect(3.0, 4.0, 18.0, 4.0, 2.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::rect(5.0, 10.0, 14.0, 4.0, 2.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::rect(7.0, 16.0, 10.0, 4.0, 2.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn petals_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::circle(12.0, 7.0, 4.5)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::circle(12.0, 17.0, 4.5)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::circle(7.0, 12.0, 4.5)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::circle(17.0, 12.0, 4.5)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn arch_shape() -> Shapes {
    Shapes::new().shape(
        paint::path("M4 20V12a8 8 0 0 1 16 0v8h-4.5v-8a3.5 3.5 0 0 0-7 0v8Z")
            .look(Look::new().using(|look, vars| look.fill(vars.current()))),
    )
}

fn hexagon_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::path("M12 2.5 20.5 7.25v9.5L12 21.5l-8.5-4.75v-9.5Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::path("M12 8 15.5 10v4L12 16l-3.5-2v-4Z")
                .look(Look::new().fill(theme().background)),
        )
}

fn split_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::circle(12.0, 12.0, 8.5)
                .look(cn([
                    Look::new().stroke_width(px(2.0)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("fill", "none"),
        )
        .shape(
            paint::path("M12 3.5a8.5 8.5 0 0 1 0 17Z")
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
}

fn tiles_shape() -> Shapes {
    Shapes::new()
        .shape(
            paint::rect(3.0, 3.0, 8.0, 8.0, 2.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::rect(13.0, 3.0, 8.0, 8.0, 4.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::rect(3.0, 13.0, 8.0, 8.0, 4.0)
                .look(Look::new().using(|look, vars| look.fill(vars.current()))),
        )
        .shape(
            paint::rect(13.0, 13.0, 8.0, 8.0, 2.0)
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
            .look(Look::new().size_6().flex_shrink_0())
            .data("aria-hidden", true)
            .shapes(shape_of(shape))
    }
}
