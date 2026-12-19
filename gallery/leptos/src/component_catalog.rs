//! The catalogue of components, as `app/components` lays it out in ndekoui:
//! `/components/<category>` shows every component of a category, in the
//! site's frame.
//!
//! ndekoui changes page without loading it again, so it brings the new
//! category back to its top. Here each link loads its page, which starts
//! there.

#[path = "../../shared/catalog.rs"]
mod catalog;
mod catalog_rail;
mod category_page;
mod component_tile;

use leptos::prelude::*;

use self::catalog::category_named;
use self::category_page::CategoryPage;
use crate::site::site_shell::SiteShell;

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
    let slug = path.strip_prefix(CATEGORY_PREFIX)?;
    let category = category_named(slug)?;
    let page = view! {
        <SiteShell>
            <CategoryPage category />
        </SiteShell>
    };
    Some(page.into_any())
}
