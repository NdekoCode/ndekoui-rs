//! Behaviour without a DOM for ndekoui-rs.
//!
//! The Leptos and Dioxus parts wrap the state machines, keyboard maps,
//! positioning, motion math, number formatting and class merging kept here,
//! so both flavours behave the same.

pub mod button;
mod js;
pub mod checkable;
pub mod composite;
pub mod list_index;
mod merge;
pub mod motion;
pub mod number_format;
mod orientation;
pub mod transition_status;
pub mod toggle;

pub use merge::cn;
pub use orientation::Orientation;
