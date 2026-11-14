//! Motion math without a DOM, as ndekoui's motion 14.9.1 does it: springs,
//! transitions with what CSS needs to play them, and presences as data. The
//! flavour crates re-export it next to their motion parts.

mod presence;
mod spring;
mod transition;

pub use presence::{
    Length, PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep, Target,
};
pub use spring::{Spring, SpringOptions, SpringSample};
pub use transition::{CssTiming, CubicBezier, Transition};
