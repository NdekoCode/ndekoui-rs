//! The page of each component the translator ported, at
//! `/view/components/<category>/<name>`, as ndekoui's
//! `app/view/components/[category]/[name]/page.tsx` shows it: the component
//! alone, in the frame of a primitive's page. The translator writes the
//! table of pages, so each component it ports gets its page.

mod table;

use dioxus::prelude::*;

pub use self::table::COMPONENT_PAGES;
use crate::item_presentation::ItemPresentation;
use crate::kit::PreviewWidth;

/// Where a component's own page lives, as `fullPagePathOf` gives it.
const COMPONENT_VIEW_PREFIX: &str = "/view/components/";

/// What separates the category from the component in that address.
const PATH_SEPARATOR: char = '/';

/// One component of the catalogue, with what its page shows.
pub struct ComponentPage {
    /// Its category, such as `button`.
    pub category: &'static str,
    /// The category's name, which the link back shows, such as `Button`.
    pub category_name: &'static str,
    /// Its registry name, such as `button-01`.
    pub name: &'static str,
    /// The title its page shows.
    pub title: &'static str,
    /// The room its preview takes, as `previewWidthOf` gives it.
    pub width: PreviewWidth,
    /// Draws the component.
    pub demo: fn() -> Element,
}

impl PartialEq for ComponentPage {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

fn is_page(page: &ComponentPage, category: &str, name: &str) -> bool {
    let is_same_category = page.category == category;
    let is_same_name = page.name == name;
    is_same_category && is_same_name
}

/// The component that `path` names, as `entryOf` finds it.
pub fn component_page_at(path: &str) -> Option<&'static ComponentPage> {
    let rest = path.strip_prefix(COMPONENT_VIEW_PREFIX)?;
    let (category, name) = rest.split_once(PATH_SEPARATOR)?;
    let mut pages = COMPONENT_PAGES.iter();
    pages.find(|page| is_page(page, category, name))
}

/// The address of a component's own page, as `fullPagePathOf` gives it.
pub fn full_page_path_of(category: &str, name: &str) -> String {
    format!("{COMPONENT_VIEW_PREFIX}{category}{PATH_SEPARATOR}{name}")
}

/// Where the link back from a component's page points: the component in
/// its category's catalogue, as `catalogAnchorPathOf` gives it.
fn catalog_anchor_path_of(category: &str, name: &str) -> String {
    format!("/components/{category}#{name}")
}

/// One component alone on its page.
pub fn component_view_page(page: &'static ComponentPage) -> Element {
    let page_title = format!("{} - ndekoui", page.title);
    let back_href = catalog_anchor_path_of(page.category, page.name);
    let demo = page.demo;
    rsx! {
        document::Title { "{page_title}" }
        ItemPresentation {
            title: page.title,
            item_name: page.name,
            back_label: page.category_name,
            back_href,
            width: page.width,
            {demo()}
        }
    }
}
