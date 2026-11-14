//! Behaviour without a DOM for ndekoui-rs.
//!
//! The Leptos and Dioxus parts wrap the state machines, keyboard maps,
//! positioning, motion math and class merging kept here, so both flavours
//! behave the same.

pub mod button;
mod merge;
pub mod motion;

pub use merge::cn;
