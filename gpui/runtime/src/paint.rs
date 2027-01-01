//! What GPUI cannot draw by itself: mixed colours, rich gradients, masks, grain, blur, svg shapes.

pub mod color;
pub mod gradient;
pub mod picture;
pub(crate) mod shade;
pub mod vector;

pub use color::{hex, mix, mix_oklch, oklab, oklch, transparent};
pub use gradient::{ConicGradient, Layer, RadialGradient, Edge};
pub use picture::{Picture, paint_svg, picture};
pub use vector::{Shape, Vector, circle, ellipse, line, path, polyline, rect, vector};
