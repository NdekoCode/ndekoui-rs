mod details;
mod table;

use dioxus::prelude::*;

use self::details::{BUNDLE_DETAILS, BUNDLE_GROUPS};
pub use self::table::BUNDLE_PAGES;

const VIEW_PREFIX: &str = "/view/";

const PATH_SEPARATOR: char = '/';

const PRESENT_SUFFIX: &str = "/present";

pub struct BundlePage {
    pub kind: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub demo: fn() -> Element,
}

#[derive(PartialEq, Eq)]
pub struct BundleGroup {
    pub kind: &'static str,
    pub slug: &'static str,
    pub name: &'static str,
}

pub struct BundleDetails {
    pub name: &'static str,
    pub description: &'static str,
    pub preview_height: Option<u32>,
}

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

pub fn bundle_page_at(path: &str) -> Option<&'static BundlePage> {
    let rest = path.strip_prefix(VIEW_PREFIX)?;
    let (kind, rest) = rest.split_once(PATH_SEPARATOR)?;
    let (group, name) = rest.split_once(PATH_SEPARATOR)?;
    let mut pages = BUNDLE_PAGES.iter();
    pages.find(|page| is_page(page, kind, group, name))
}

pub fn presented_bundle_at(path: &str) -> Option<&'static BundlePage> {
    let view_path = path.strip_suffix(PRESENT_SUFFIX)?;
    bundle_page_at(view_path)
}

pub fn view_path_of(page: &BundlePage) -> String {
    format!("/view/{}/{}/{}", page.kind, page.group, page.name)
}

pub fn present_path_of(page: &BundlePage) -> String {
    let view_path = view_path_of(page);
    format!("{view_path}{PRESENT_SUFFIX}")
}

pub fn entry_anchor_path_of(page: &BundlePage) -> String {
    format!("/{}/{}#{}", page.kind, page.group, page.name)
}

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

pub fn group_of(kind: &str, slug: &str) -> Option<&'static BundleGroup> {
    let mut groups = groups_of(kind).into_iter();
    groups.find(|group| group.slug == slug)
}

pub fn details_of(page: &BundlePage) -> Option<&'static BundleDetails> {
    let mut details = BUNDLE_DETAILS.iter();
    details.find(|entry| entry.name == page.name)
}

pub fn bundle_view_page(page: &'static BundlePage) -> Element {
    let page_title = format!("{} - ndekoui", page.title);
    let demo = page.demo;
    rsx! {
        document::Title { "{page_title}" }
        {demo()}
    }
}
