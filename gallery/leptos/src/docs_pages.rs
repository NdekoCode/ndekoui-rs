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
mod navigation;
#[path = "../../docs/pages.rs"]
mod pages;
mod props;
#[path = "../../docs/runners.rs"]
mod runners;
mod table_of_contents;
mod tabs;

pub use self::content::{docs_page_at, first_example_of};
pub use self::layout::DocsLayout;
pub use self::motion_highlights::MotionHighlights;
pub use self::props::MotionDocs;

use self::content::ByFlavour;

fn of_this_gallery<T: Copy>(sides: &ByFlavour<T>) -> T {
    sides.leptos
}
