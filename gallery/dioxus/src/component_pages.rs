mod table;

use dioxus::prelude::*;

pub use self::table::COMPONENT_PAGES;
use crate::item_presentation::ItemPresentation;
use crate::kit::PreviewWidth;

const COMPONENT_VIEW_PREFIX: &str = "/view/components/";

const PATH_SEPARATOR: char = '/';

pub struct ComponentPage {
    pub category: &'static str,
    pub category_name: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub width: PreviewWidth,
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

pub fn component_page_at(path: &str) -> Option<&'static ComponentPage> {
    let rest = path.strip_prefix(COMPONENT_VIEW_PREFIX)?;
    let (category, name) = rest.split_once(PATH_SEPARATOR)?;
    let mut pages = COMPONENT_PAGES.iter();
    pages.find(|page| is_page(page, category, name))
}

pub fn full_page_path_of(category: &str, name: &str) -> String {
    format!("{COMPONENT_VIEW_PREFIX}{category}{PATH_SEPARATOR}{name}")
}

fn catalog_anchor_path_of(category: &str, name: &str) -> String {
    format!("/components/{category}#{name}")
}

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
