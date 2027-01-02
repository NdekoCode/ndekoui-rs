#[path = "../../shared/motion.rs"]
pub mod motion;
mod table;

use dioxus::prelude::*;

pub use self::motion::motion_item_name_of;

use self::motion::{motion_example_path_of, motion_path_of};
use self::table::DOCS_EXAMPLES;

pub struct DocsExample {
    pub slug: &'static str,
    pub example: &'static str,
    pub title: &'static str,
    pub page_title: &'static str,
    pub anchor: &'static str,
    pub demo: fn() -> Element,
}

fn is_example_at(entry: &DocsExample, path: &str) -> bool {
    let example_path = motion_example_path_of(entry.slug, entry.example);
    example_path.as_deref() == Some(path)
}

pub fn docs_example_at(path: &str) -> Option<&'static DocsExample> {
    let mut entries = DOCS_EXAMPLES.iter();
    entries.find(|entry| is_example_at(entry, path))
}

pub fn docs_examples_of(slug: &str) -> impl Iterator<Item = &'static DocsExample> {
    let entries = DOCS_EXAMPLES.iter();
    entries.filter(move |entry| entry.slug == slug)
}

pub fn docs_anchor_path_of(slug: &str, anchor: &str) -> String {
    let page_path = motion_path_of(slug).unwrap_or_default();
    if anchor.is_empty() {
        return page_path;
    }
    format!("{page_path}#{anchor}")
}
