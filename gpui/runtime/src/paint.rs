//! What GPUI cannot draw by itself: mixed colours, rich gradients, masks, grain, blur, svg shapes.

pub mod color;
pub mod gradient;
mod outline;
pub mod picture;
pub(crate) mod shade;
mod strokes;
pub mod vector;

pub use color::{hex, mix, mix_oklch, oklab, oklch, transparent};
pub use gradient::{ConicGradient, Edge, Layer, RadialGradient};
pub use picture::{Picture, natural_size, paint_svg, picture, source_of};
pub use vector::{
    Shape, Shapes, Vector, circle, circle_at, ellipse, line, markup, number, path, points,
    polyline, rect, text, vector, vector_in, vector_of_box,
};
