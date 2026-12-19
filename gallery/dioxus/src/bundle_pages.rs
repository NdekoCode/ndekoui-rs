//! The page of each block and template the translator ported, at
//! `/view/blocks/<group>/<name>` and `/view/templates/<group>/<name>`, as
//! ndekoui's `app/view/[kind]/[group]/[name]/page.tsx` shows it: the item
//! alone, with nothing around it, which is what every preview frame of
//! ndekoui's site loads. The translator writes the table of pages, so each
//! item it ports gets its page.

mod table;

use dioxus::prelude::*;

pub use self::table::BUNDLE_PAGES;

/// Where the pages of blocks and templates live, as `viewPathOf` gives them.
const VIEW_PREFIX: &str = "/view/";

/// What separates the kind, the group and the item in that address.
const PATH_SEPARATOR: char = '/';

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

/// One block or template alone on its page.
pub fn bundle_view_page(page: &'static BundlePage) -> Element {
    let page_title = format!("{} - ndekoui", page.title);
    let demo = page.demo;
    rsx! {
        document::Title { "{page_title}" }
        {demo()}
    }
}
