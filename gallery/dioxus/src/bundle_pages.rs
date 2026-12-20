//! The page of each block and template the translator ported, at
//! `/view/blocks/<group>/<name>` and `/view/templates/<group>/<name>`, as
//! ndekoui's `app/view/[kind]/[group]/[name]/page.tsx` shows it: the item
//! alone, with nothing around it, which is what every preview frame of
//! ndekoui's site loads. The translator writes the table of pages, so each
//! item it ports gets its page.

mod details;
mod table;

use dioxus::prelude::*;

use self::details::{BUNDLE_DETAILS, BUNDLE_GROUPS};
pub use self::table::BUNDLE_PAGES;

/// Where the pages of blocks and templates live, as `viewPathOf` gives them.
const VIEW_PREFIX: &str = "/view/";

/// What separates the kind, the group and the item in that address.
const PATH_SEPARATOR: char = '/';

/// What the address of an item's full page adds to its bare one, as
/// `presentPathOf` gives it.
const PRESENT_SUFFIX: &str = "/present";

/// One block or template, with what its page shows.
pub struct BundlePage {
    /// `blocks` or `templates`.
    pub kind: &'static str,
    /// Its group, such as `features`.
    pub group: &'static str,
    /// Its registry name, such as `features-02`.
    pub name: &'static str,
    /// The title its page gives the document.
    pub title: &'static str,
    /// Draws the item.
    pub demo: fn() -> Element,
}

/// One group of blocks or templates, as ndekoui names it.
#[derive(PartialEq, Eq)]
pub struct BundleGroup {
    /// `blocks` or `templates`.
    pub kind: &'static str,
    /// Its place in an address, such as `agent-ops`.
    pub slug: &'static str,
    /// The name its page shows, such as `Agent operations`.
    pub name: &'static str,
}

/// What the listings say of a block or a template, besides its title.
pub struct BundleDetails {
    /// Its registry name, such as `features-02`.
    pub name: &'static str,
    pub description: &'static str,
    /// The height of its preview frame in pixels, when it sets one.
    pub preview_height: Option<u32>,
}

// The name is the page's own, and a `fn` has no equality worth reading.
impl PartialEq for BundlePage {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

fn is_page(page: &BundlePage, kind: &str, group: &str, name: &str) -> bool {
    let is_same_kind = page.kind == kind;
    let is_same_group = page.group == group;
    let is_same_name = page.name == name;
    let is_same_place = is_same_kind && is_same_group;
    is_same_place && is_same_name
}

/// The block or template that `path` names, as `bundleEntryOf` finds it.
pub fn bundle_page_at(path: &str) -> Option<&'static BundlePage> {
    let rest = path.strip_prefix(VIEW_PREFIX)?;
    let (kind, rest) = rest.split_once(PATH_SEPARATOR)?;
    let (group, name) = rest.split_once(PATH_SEPARATOR)?;
    let mut pages = BUNDLE_PAGES.iter();
    pages.find(|page| is_page(page, kind, group, name))
}

/// The block or template whose full page `path` names.
pub fn presented_bundle_at(path: &str) -> Option<&'static BundlePage> {
    let view_path = path.strip_suffix(PRESENT_SUFFIX)?;
    bundle_page_at(view_path)
}

/// The item alone, with nothing around it: the source of every preview
/// frame.
pub fn view_path_of(page: &BundlePage) -> String {
    format!("/view/{}/{}/{}", page.kind, page.group, page.name)
}

/// The item in a spacious frame under a slim bar, for the full-page link.
pub fn present_path_of(page: &BundlePage) -> String {
    let view_path = view_path_of(page);
    format!("{view_path}{PRESENT_SUFFIX}")
}

/// The group page scrolled to the item.
pub fn entry_anchor_path_of(page: &BundlePage) -> String {
    format!("/{}/{}#{}", page.kind, page.group, page.name)
}

/// The blocks or templates of `group` that the gallery has, in order.
pub fn entries_of(group: &BundleGroup) -> Vec<&'static BundlePage> {
    let mut entries = Vec::new();
    for page in BUNDLE_PAGES {
        let is_same_kind = page.kind == group.kind;
        let is_same_group = page.group == group.slug;
        if is_same_kind && is_same_group {
            entries.push(page);
        }
    }
    entries
}

/// The groups of `kind` with an item the gallery has, in order.
pub fn groups_of(kind: &str) -> Vec<&'static BundleGroup> {
    let mut groups = Vec::new();
    for group in BUNDLE_GROUPS {
        let is_same_kind = group.kind == kind;
        let has_entries = !entries_of(group).is_empty();
        if is_same_kind && has_entries {
            groups.push(group);
        }
    }
    groups
}

/// The group of `kind` called `slug`, when the gallery has one of its items.
pub fn group_of(kind: &str, slug: &str) -> Option<&'static BundleGroup> {
    let mut groups = groups_of(kind).into_iter();
    groups.find(|group| group.slug == slug)
}

/// What the listings say of `page`.
pub fn details_of(page: &BundlePage) -> Option<&'static BundleDetails> {
    let mut details = BUNDLE_DETAILS.iter();
    details.find(|entry| entry.name == page.name)
}

/// One block or template alone on its page.
pub fn bundle_view_page(page: &'static BundlePage) -> Element {
    let page_title = format!("{} - ndekoui", page.title);
    let demo = page.demo;
    rsx! {
        document::Title { "{page_title}" }
        {demo()}
    }
}
