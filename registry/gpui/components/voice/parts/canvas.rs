use gpui::{LineCap, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, point};
use ndekoui_gpui::prelude::*;

/// A line from one distance of the centre to another. The angle starts on the right and turns clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spoke {
    pub angle: f64,
    pub from: f64,
    pub to: f64,
}

pub fn round_stroke(width: f64) -> PathBuilder {
    let options = StrokeOptions {
        line_width: width as f32,
        line_cap: LineCap::Round,
        ..StrokeOptions::default()
    };
    PathBuilder::default().with_style(PathStyle::Stroke(options))
}

pub fn place_around(centre: Point<Pixels>, angle: f64, distance: f64) -> Point<Pixels> {
    let across = angle.cos() * distance;
    let down = angle.sin() * distance;
    let x = centre.x + px(across as f32);
    let y = centre.y + px(down as f32);
    point(x, y)
}

pub fn paint_spokes(
    window: &mut Window,
    centre: Point<Pixels>,
    spokes: &[Spoke],
    width: f64,
    color: Hsla,
) {
    if spokes.is_empty() {
        return;
    }
    let mut path = round_stroke(width);
    for spoke in spokes {
        path.move_to(place_around(centre, spoke.angle, spoke.from));
        path.line_to(place_around(centre, spoke.angle, spoke.to));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
