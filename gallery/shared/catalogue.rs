//! The categories of components and the groups of blocks and templates the
//! gallery has, read from its own tables of pages. Both galleries include
//! this file, so each lists what its own tables hold.

use crate::bundle_pages::BUNDLE_PAGES;
use crate::component_pages::COMPONENT_PAGES;

/// The kind of the blocks in the table of bundles, and their address.
pub const BLOCKS: &str = "blocks";

/// The kind of the templates in the table of bundles, and their address.
pub const TEMPLATES: &str = "templates";

/// A page of the catalogue that lists items: a category of components, or a
/// group of blocks or templates.
pub struct CatalogueGroup {
    /// Its name in the address, such as `agent-chat`.
    pub slug: &'static str,
    /// The name the site shows, such as `Agent chat`.
    pub name: String,
    /// How many items it lists.
    pub count: usize,
}

/// The slug as words: `agent-chat` is `Agent chat`.
fn sentence_of(slug: &str) -> String {
    let words = slug.replace('-', " ");
    let mut letters = words.chars();
    let Some(first) = letters.next() else {
        return words;
    };
    let capital = first.to_ascii_uppercase();
    let rest = letters.as_str();
    format!("{capital}{rest}")
}

/// The name of a group of blocks or templates, as ndekoui's
/// `app/<kind>/_generated/index.ts` gives it. The table of pages only holds
/// the slug, which spells every name but these.
pub fn bundle_group_name_of(slug: &str) -> String {
    match slug {
        "agent-ops" => "Agent operations".to_string(),
        "ai-data" => "AI data".to_string(),
        "ai-product" => "AI product".to_string(),
        "ctas" => "Calls to action".to_string(),
        "faqs" => "FAQ".to_string(),
        _ => sentence_of(slug),
    }
}

/// Counts one more item in the group of `slug`, which joins the list with
/// its first item.
fn count_item(groups: &mut Vec<CatalogueGroup>, slug: &'static str, name: impl Fn() -> String) {
    let known = groups.iter_mut().find(|group| group.slug == slug);
    if let Some(group) = known {
        group.count += 1;
        return;
    }
    groups.push(CatalogueGroup {
        slug,
        name: name(),
        count: 1,
    });
}

/// The categories of components, in catalogue order.
pub fn component_categories() -> Vec<CatalogueGroup> {
    let mut categories = Vec::new();
    for page in COMPONENT_PAGES {
        count_item(&mut categories, page.category, || {
            page.category_name.to_string()
        });
    }
    categories
}

/// The groups of `kind`, blocks or templates, in catalogue order.
pub fn bundle_groups_of(kind: &str) -> Vec<CatalogueGroup> {
    let mut groups = Vec::new();
    let pages = BUNDLE_PAGES.iter().filter(|page| page.kind == kind);
    for page in pages {
        count_item(&mut groups, page.group, || bundle_group_name_of(page.group));
    }
    groups
}
