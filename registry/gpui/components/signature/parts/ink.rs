use ndekoui_gpui::prelude::*;

use crate::components::ui::signature_pad::{Stroke, StrokePoint};

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .starting(|look| look.translate_y(px(0.0)))
        })
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

const FEWEST_POINTS: usize = 8;

pub fn is_signed(strokes: &[Stroke]) -> bool {
    let points: usize = strokes.iter().map(Vec::len).sum();
    points >= FEWEST_POINTS
}

fn stroke_of(points: &[(f64, f64)]) -> Stroke {
    points
        .iter()
        .map(|(x, y)| StrokePoint { x: *x, y: *y })
        .collect()
}

pub fn sample_initials() -> Vec<Stroke> {
    vec![
        stroke_of(&[
            (360.0, 290.0),
            (380.0, 170.0),
            (396.0, 110.0),
            (412.0, 180.0),
            (436.0, 250.0),
            (462.0, 180.0),
            (484.0, 112.0),
            (494.0, 190.0),
            (506.0, 292.0),
        ]),
        stroke_of(&[
            (628.0, 142.0),
            (596.0, 110.0),
            (560.0, 134.0),
            (572.0, 182.0),
            (616.0, 214.0),
            (622.0, 264.0),
            (580.0, 294.0),
            (538.0, 270.0),
        ]),
    ]
}
