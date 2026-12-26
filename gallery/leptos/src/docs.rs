mod table;

use leptos::prelude::*;

use self::table::DOCS_EXAMPLES;

const DOCS_VIEW_PREFIX: &str = "/view/docs/";

const PATH_SEPARATOR: char = '/';

const MOTION_ITEM_PREFIX: &str = "motion-";

pub struct DocsExample {
    pub slug: &'static str,
    pub example: &'static str,
    pub title: &'static str,
    pub page_title: &'static str,
    pub anchor: &'static str,
    pub demo: fn() -> AnyView,
}

fn is_example(entry: &DocsExample, slug: &str, example: &str) -> bool {
    let is_same_slug = entry.slug == slug;
    let is_same_example = entry.example == example;
    is_same_slug && is_same_example
}

pub fn docs_example_at(path: &str) -> Option<&'static DocsExample> {
    let rest = path.strip_prefix(DOCS_VIEW_PREFIX)?;
    let (slug, example) = rest.split_once(PATH_SEPARATOR)?;
    let mut entries = DOCS_EXAMPLES.iter();
    entries.find(|entry| is_example(entry, slug, example))
}

pub fn motion_item_name_of(slug: &str) -> String {
    let has_prefix = slug.starts_with(MOTION_ITEM_PREFIX);
    if has_prefix {
        return slug.to_string();
    }
    format!("{MOTION_ITEM_PREFIX}{slug}")
}

pub fn docs_anchor_path_of(slug: &str, anchor: &str) -> String {
    if anchor.is_empty() {
        return format!("/docs/{slug}");
    }
    format!("/docs/{slug}#{anchor}")
}
