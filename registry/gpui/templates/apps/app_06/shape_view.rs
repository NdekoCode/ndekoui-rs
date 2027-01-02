use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use super::data::PAINTS;
use super::model::{Kind, Shape};

/// How far the line of a text goes up, in its own height, for its letters to stand at 0.8 of it.
const TEXT_LIFT: f64 = 0.055;

/// The box of a shape on the page, at this zoom.
pub fn box_look_of(shape: &Shape, zoom: f64) -> Look {
    let length = |units: f64| px((units * zoom) as f32);
    Look::new()
        .absolute()
        .left(length(shape.x))
        .top(length(shape.y))
        .w(length(shape.width))
        .h(length(shape.height))
}

/// A drawing pulled to the box of its shape.
fn drawn(shape: paint::Shape, color: Hsla) -> AnyElement {
    paint::vector(1.0, 1.0)
        .stretched()
        .look(Look::new().size_full())
        .shape(shape.look(Look::new().fill(color)))
        .into_any_element()
}

pub struct ShapeView {
    key: Key,
    shape: Shape,
    zoom: f64,
}

component!(ShapeView);

#[allow(dead_code)]
impl ShapeView {
    #[track_caller]
    pub fn new(shape: Shape, zoom: f64) -> Self {
        Self {
            key: Key::here(),
            shape,
            zoom,
        }
    }
}

impl RenderOnce for ShapeView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shape, zoom, .. } = self;

        let color = (PAINTS[shape.paint].color)();
        let opacity = shape.opacity / 100.0;
        let shown = Look::new().size_full().opacity(opacity as f32);
        match shape.kind {
            Kind::Rectangle => {
                let radius = shape.radius * zoom;
                div().look(shown.bg(color).rounded(px(radius as f32)))
            }
            Kind::Ellipse => div()
                .look(shown)
                .child(drawn(paint::ellipse(0.5, 0.5, 0.5, 0.5), color)),
            Kind::Triangle => div()
                .look(shown)
                .child(drawn(paint::points("polygon", "0.5,0 1,1 0,1"), color)),
            Kind::Text => {
                let height = shape.height * zoom;
                let lift = height * TEXT_LIFT;
                let look = shown
                    .relative()
                    .top(px(-lift as f32))
                    .text_color(color)
                    .text_size(px(height as f32))
                    .line_height(relative(1.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .select_none();
                div().look(look).child(shape.text)
            }
        }
    }
}
