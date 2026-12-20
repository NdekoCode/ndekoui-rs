//! The catalogue of components, as `app/components` lays it out in ndekoui:
//! `/components` lists the categories in their families, and
//! `/components/<category>` shows every component of one. Both sit in the
//! site's frame.
//!
//! ndekoui changes page without loading it again, so it brings the new
//! category back to its top. Here each link loads its page, which starts
//! there.

#[path = "../../shared/catalog.rs"]
mod catalog;
mod catalog_rail;
mod category_page;
mod category_thumbnail;
mod component_tile;
mod index_page;

use leptos::prelude::*;

use self::catalog::category_named;
use self::category_page::CategoryPage;
use self::index_page::ComponentsIndexPage;
use crate::site::site_shell::SiteShell;

const COMPONENTS_PATH: &str = "/components";

const CATEGORY_PREFIX: &str = "/components/";

fn category_path_of(slug: &str) -> String {
    format!("{CATEGORY_PREFIX}{slug}")
}

/// The value of `aria-current` on a link to a category.
fn aria_current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

/// The page of the catalogue that `path` names, when there is one.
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
