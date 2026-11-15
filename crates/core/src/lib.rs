//! Behaviour without a DOM for ndekoui-rs.
//!
//! The Leptos and Dioxus parts wrap the state machines, keyboard maps,
//! positioning, motion math, number formatting and class merging kept here,
//! so both flavours behave the same.

pub mod button;
mod js;
pub mod checkable;
mod merge;
pub mod motion;
pub mod number_format;
mod orientation;
pub mod transition_status;

pub use merge::cn;
pub use orientation::Orientation;
