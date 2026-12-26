#![allow(dead_code, reason = "an item uses only some of the helpers")]

use crate::components::ui::signature_pad::{Stroke, StrokePoint};

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const ENTER: &str = "transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:transition-opacity motion-reduce:starting:translate-y-0";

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
