//! Motion math without a DOM, as ndekoui's motion 14.9.1 does it. The
//! flavour crates re-export it next to their motion parts.

mod spring;

pub use spring::{Spring, SpringOptions, SpringSample};
