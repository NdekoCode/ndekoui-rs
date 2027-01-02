#[path = "../../shared/catalog.rs"]
mod catalog;
mod catalog_rail;
mod category_list;
mod category_page;
mod category_thumbnail;
mod component_tile;
mod index_page;
mod motion_tile;

use leptos::prelude::*;

pub use self::catalog_rail::CatalogRail;

use self::catalog::category_named;
use self::category_page::CategoryPage;
use self::index_page::ComponentsIndexPage;
use crate::site::site_shell::SiteShell;

const COMPONENTS_PATH: &str = "/components";

const CATEGORY_PREFIX: &str = "/components/";

pub fn category_path_of(slug: &str) -> String {
    format!("{CATEGORY_PREFIX}{slug}")
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

pub fn component_catalog_page_at(path: &str) -> Option<AnyView> {
    if path == COMPONENTS_PATH {
        let page = view! {
            <SiteShell>
                <ComponentsIndexPage />
            </SiteShell>
        };
        return Some(page.into_any());
    }
    let slug = path.strip_prefix(CATEGORY_PREFIX)?;
    let category = category_named(slug)?;
    let page = view! {
        <SiteShell>
            <CategoryPage category />
        </SiteShell>
    };
    Some(page.into_any())
}
