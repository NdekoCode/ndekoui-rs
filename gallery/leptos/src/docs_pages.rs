mod blocks;
mod code;
#[path = "../../docs/content.rs"]
mod content;
mod example;
#[path = "../../docs/gpui.rs"]
mod gpui;
#[path = "../../docs/introduction.rs"]
mod introduction;
mod layout;
mod motion_highlights;
mod motion_index;
mod navigation;
#[path = "../../docs/pages.rs"]
mod pages;
#[path = "../../docs/runners.rs"]
mod runners;
mod table_of_contents;
mod tabs;

pub use self::content::{docs_page_at, docs_path_of, shown_groups, shown_items_of};
pub use self::layout::DocsLayout;

use self::content::ByFlavour;

fn of_this_gallery<T: Copy>(sides: &ByFlavour<T>) -> T {
    sides.leptos
}
