pub mod accordion;
pub mod aria_calendar;
pub mod aria_date_field;
pub mod aria_date_picker;
pub mod aria_interactions;
pub mod aria_list_box;
pub mod checkbox;
pub mod combobox;
pub mod command;
pub mod control;
pub mod day_picker;
pub mod dismiss;
pub mod dnd;
pub mod field_scope;
pub mod file_drop;
pub mod focus_trap;
pub mod hover;
pub mod input;
pub mod input_mask;
pub mod keyboard;
pub mod labels;
pub mod layer;
pub mod menu;
pub mod navigation_menu;
pub mod number_field;
pub mod payment_inputs;
pub mod pointer_area;
pub mod popover;
pub mod position;
pub mod preview_card;
pub mod radio_group;
pub mod select;
pub mod slider;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text_field;
pub mod toast;
pub mod tooltip;
pub mod tree;
pub mod window_scroll;

/// What each window draws once, last under its root: the voice of `announce`.
#[track_caller]
pub fn window_layers() -> impl gpui::IntoElement {
    crate::live_announcer::LiveAnnouncer::new()
}
