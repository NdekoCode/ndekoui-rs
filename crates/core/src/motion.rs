//! Motion math without a DOM, as ndekoui's motion 14.9.1 does it: springs,
//! transitions with what CSS needs to play them, and presences as data, for
//! one element or the rows of a keyed list, with the pins that pop leaving
//! rows out of the flow. The flavour crates re-export it next to their
//! motion parts.

mod pop;
mod presence;
mod presence_list;
mod spring;
mod transition;

pub use pop::{Point, PopBox, PopMeasure, with_pin};
pub use presence::{
    Length, PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep, Target,
};
pub use presence_list::{PresenceListEntry, PresenceListState, PresenceMode};
pub use spring::{Spring, SpringOptions, SpringSample};
pub use transition::{CssTiming, CubicBezier, Transition};
