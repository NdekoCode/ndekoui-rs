//! The Leptos side of ndekoui-rs: what the items copied into a project
//! import, such as the icons, `cn`, the motion module, the number format
//! and the text stream.

pub mod accordion;
pub mod agent_run;
pub mod avatar;
pub mod button;
mod checkable;
pub mod checkbox;
mod click;
pub mod clipboard;
pub mod collapsible;
pub mod composite;
pub mod date;
pub mod day_picker;
pub mod dialog;
pub mod dismiss;
pub mod field;
pub mod focus_open;
pub mod focus_trap;
pub mod hover_intent;
pub mod icons;
mod id;
pub mod input;
pub mod internal_backdrop;
mod labelable;
pub mod list_navigation;
mod listener;
pub mod motion;
pub mod object_url;
pub mod portal;
pub mod position;
pub mod scroll_area;
pub mod scroll_lock;
pub mod separator;
mod spread;
pub mod stick_to_bottom;
pub mod switch;
pub mod tabs;
pub mod time;
pub mod toggle;
pub mod toggle_group;
pub mod tooltip;
pub mod tree;
pub mod typeahead;
pub mod visibility;

pub use id::use_id;
pub use motion::use_prefers_reduced_motion;
pub use ndekoui_core::Orientation;
pub use ndekoui_core::cn;
pub use ndekoui_core::highlight;
pub use ndekoui_core::json;
pub use ndekoui_core::markdown;
pub use ndekoui_core::mesh;
pub use ndekoui_core::number_format;
pub use ndekoui_core::seeded;
pub use ndekoui_core::text_stream;
