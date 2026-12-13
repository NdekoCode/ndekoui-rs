//! Behaviour without a DOM for ndekoui-rs.
//!
//! The Leptos and Dioxus parts wrap the state machines, keyboard maps,
//! positioning, motion math, number formatting, text streams and class
//! merging kept here, so both flavours behave the same.

pub mod accordion;
pub mod agent_run;
pub mod aria_calendar;
pub mod aria_date_field;
pub mod aria_interactions;
pub mod autoplay;
pub mod avatar;
pub mod button;
pub mod character_limit;
pub mod checkable;
pub mod checkbox_tree;
pub mod collapsible;
pub mod combobox;
pub mod command;
pub mod composite;
pub mod date;
pub mod date_format;
pub mod day_picker;
pub mod demonstration;
pub mod dismiss;
pub mod field;
pub mod file_drop;
pub mod file_upload;
pub mod focus_open;
pub mod hatch;
pub mod highlight;
pub mod hover_intent;
pub mod instant_type;
pub mod is_narrow;
mod js;
pub mod json;
pub mod kept_height;
pub mod list_index;
pub mod list_navigation;
pub mod markdown;
pub mod media_clock;
pub mod menu;
mod merge;
pub mod mesh;
pub mod motion;
pub mod navigation_menu;
pub mod number_format;
mod orientation;
pub mod otp_field;
pub mod pagination;
pub mod popup;
pub mod position;
pub mod progress;
pub mod radio_group;
pub mod run_session;
pub mod scroll_area;
pub mod scroll_lock;
pub mod seeded;
pub mod select;
pub mod session;
pub mod slider;
pub mod slider_input;
pub mod speech_envelope;
pub mod stick_to_bottom;
pub mod tabbable;
pub mod tabs;
pub mod text_pattern;
pub mod text_stream;
pub mod toast;
pub mod toggle;
pub mod transition_status;
pub mod tree;
pub mod tree_features;
pub mod typeahead;

pub use js::{js_cos, js_sin};
pub use merge::cn;
pub use orientation::Orientation;
