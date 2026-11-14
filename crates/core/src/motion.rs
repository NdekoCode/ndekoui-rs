//! Motion math without a DOM, as ndekoui's motion 14.9.1 does it: springs,
//! and transitions with what CSS needs to play them. The flavour crates
//! re-export it next to their motion parts.

mod spring;
mod transition;

pub use spring::{Spring, SpringOptions, SpringSample};
pub use transition::{CssTiming, CubicBezier, Transition};
