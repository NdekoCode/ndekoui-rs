//! The Dioxus side of ndekoui-rs: what the items copied into a project
//! import, such as the icons, `cn` and the motion module.

pub mod button;
pub mod icons;
pub mod motion;

pub use motion::use_prefers_reduced_motion;
pub use ndekoui_core::cn;
