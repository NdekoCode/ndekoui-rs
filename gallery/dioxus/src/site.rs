//! The parts of ndekoui's site that frame the gallery's pages.

pub mod bundle_tiles;
#[path = "../../shared/catalogue.rs"]
pub mod catalogue;
pub mod code_dialog;
pub mod copy_button;
mod full_page_button;
pub mod install_command;
pub mod lazy_preview;
pub mod logo;
#[path = "../../shared/navigation.rs"]
mod navigation;
pub mod near_screen;
pub mod not_found;
pub mod offscreen_pause;
pub mod page_events;
pub mod preview_stage;
#[path = "../../shared/rust_tones.rs"]
mod rust_tones;
mod scaled_frame;
#[allow(dead_code, reason = "only the home page ends with the footer")]
pub mod site_footer;
pub mod site_header;
mod site_search;
pub mod site_shell;
pub mod theme;
pub mod theme_toggle;
pub mod tile_header;
