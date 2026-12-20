//! The list of every category beside the page of one, as
//! `app/components/_catalog/catalog-rail.tsx` draws it on a wide screen: the
//! families, and in each its categories with their counts.

use leptos::prelude::*;

use super::catalog::{Category, PublishedFamily, published_families};
use super::{aria_current_of, category_path_of};

/// The classes of a category's link.
const RAIL_LINK: &str = "flex h-7 items-center gap-2 rounded-md px-2 text-[13px] text-muted-foreground outline-none transition-colors hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 aria-[current=page]:bg-foreground/5 aria-[current=page]:font-medium aria-[current=page]:text-foreground";

fn link_of(category: Category, current_slug: &str) -> impl IntoView + use<> {
    let is_current = category.slug == current_slug;
    let href = category_path_of(category.slug);
    let count = category.pages.len();
    view! {
        <a href=href aria-current=aria_current_of(is_current) class=RAIL_LINK>
            <span class="truncate">{category.name}</span>
            <span class="text-muted-foreground/80 ms-auto text-[11px] tabular-nums">{count}</span>
        </a>
    }
}

fn family_of(family: PublishedFamily, current_slug: &str) -> impl IntoView + use<> {
    let categories = family.categories.into_iter();
    let links = categories.map(|category| link_of(category, current_slug));
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-1">
            <p class="text-muted-foreground/80 px-2 pb-1 text-xs font-medium">{family.name}</p>
            {links}
        </div>
    }
}

#[component]
pub fn CatalogRail(current_slug: &'static str) -> impl IntoView {
    let families = published_families().into_iter();
    let families = families.map(|family| family_of(family, current_slug));
    let families = families.collect_view();
    view! {
        <nav
            aria-label="Component categories"
            class="sticky top-20 hidden max-h-[calc(100dvh-6rem)] flex-col gap-5 overflow-y-auto pb-6 lg:flex"
        >
            {families}
        </nav>
    }
}
