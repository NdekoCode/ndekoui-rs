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

include!(concat!(env!("OUT_DIR"), "/docs_sources.rs"));

/// The side of a page's data that is about Leptos.
fn of_this_gallery<T: Copy>(sides: &ByFlavour<T>) -> T {
    sides.leptos
}

/// The Rust file `name`, such as `core/word_roll.rs`, when the gallery has
/// it.
fn source_of(name: &str) -> Option<&'static str> {
    let mut sources = DOCS_SOURCES.iter();
    let (_, source) = sources.find(|(file, _)| *file == name)?;
    Some(source)
}
