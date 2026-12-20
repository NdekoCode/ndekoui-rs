//! What the page of themes computes, shared by the two galleries: the colours
//! and their contrast, the presets, and the generator that turns a hue into a
//! theme. It is the port of the `lib/theme-*.ts` files of ndekoui's site, and
//! it knows neither framework.

pub mod code;
pub mod colours;
pub mod css;
pub mod generator;
pub mod neutrals;
pub mod presets;
pub mod share;
