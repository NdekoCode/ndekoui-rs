//! The documentation, at `/docs`, `/docs/installation` and `/docs/<slug>`,
//! as ndekoui's `app/docs` draws it. The pages are data that
//! tools/docs/convert.mjs writes from ndekoui's, for both galleries. A page
//! joins the navigation once its component and one of its examples are in
//! the gallery.

mod blocks;
mod code;
#[path = "../../docs/content.rs"]
mod content;
mod example;
mod layout;
mod navigation;
#[path = "../../docs/pages.rs"]
mod pages;
mod table_of_contents;
mod tabs;

pub use self::content::{docs_page_at, docs_path_of, shown_groups, shown_items_of};
pub use self::layout::DocsLayout;

use self::content::ByFlavour;

/// The side of a page's data that is about Dioxus.
fn of_this_gallery<T: Copy>(sides: &ByFlavour<T>) -> T {
    sides.dioxus
}
