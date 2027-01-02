pub mod bundle_tiles;
#[path = "../../shared/catalogue.rs"]
pub mod catalogue;
pub mod category_tray;
pub mod chip_turn;
pub mod code_dialog;
#[path = "../../shared/code_files.rs"]
pub mod code_files;
pub mod code_preview;
pub mod copy_button;
pub mod copy_field;
#[path = "../../shared/framework_choice.rs"]
mod framework_choice;
pub mod framework_code;
pub mod framework_switch;
#[path = "../../shared/frameworks.rs"]
pub mod frameworks;
pub mod full_page_button;
pub mod install_command;
pub mod lazy_preview;
pub mod library_card;
pub mod logo;
#[path = "../../shared/navigation.rs"]
pub mod navigation;
pub mod near_screen;
pub mod not_found;
pub mod offscreen_pause;
pub mod page_events;
pub mod page_heading;
pub mod palette;
#[path = "../../shared/preview.rs"]
pub mod preview;
pub mod preview_note;
pub mod preview_stage;
pub mod question_cards;
pub mod replay_button;
#[path = "../../shared/rust_tones.rs"]
mod rust_tones;
mod scaled_frame;
pub mod scroll;
mod section_menu;
mod section_navigation;
pub mod site_footer;
pub mod site_header;
mod site_search;
pub mod site_shell;
pub mod theme;
pub mod theme_switch;
pub mod theme_toggle;
pub mod tile_header;
#[path = "../../shared/tile_rows.rs"]
pub mod tile_rows;
#[path = "../../shared/title_chip.rs"]
pub mod title_chip;
pub mod tray;
#[path = "../../shared/tray_style.rs"]
pub mod tray_style;

pub fn query_of(route: &str) -> &str {
    let without_fragment = route.split('#').next().unwrap_or_default();
    let parts = without_fragment.split_once('?');
    parts.map_or("", |(_, query)| query)
}
