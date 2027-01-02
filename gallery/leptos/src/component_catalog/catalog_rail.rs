use leptos::prelude::*;

use super::catalog::{Category, PublishedFamily, published_families};
use super::category_list::CategoryList;
use super::{aria_current_of, category_path_of};
use crate::docs::docs_examples_of;
use crate::docs::motion::motion_path_of;

const RAIL_LINK: &str = "flex h-7 shrink-0 items-center gap-2 rounded-full px-3 text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:ring-inset aria-[current=page]:bg-foreground/[0.06] aria-[current=page]:font-medium aria-[current=page]:text-foreground aria-[current=true]:font-medium aria-[current=true]:text-foreground";

const MOTION_LIST: &str = "border-border ms-4 flex flex-col gap-0.5 border-s ps-1.5";

/// The open category is the page itself, or holds the animated component whose page is open.
fn category_mark_of(is_open: bool, current_motion: Option<&str>) -> Option<&'static str> {
    if is_open && current_motion.is_some() {
        return Some("true");
    }
    aria_current_of(is_open)
}

fn motion_link_of(slug: &str, current_motion: Option<&str>) -> Option<impl IntoView + use<>> {
    let href = motion_path_of(slug)?;
    let entry = docs_examples_of(slug).next()?;
    let is_current = current_motion == Some(slug);
    Some(view! {
        <li>
            <a href=href aria-current=aria_current_of(is_current) class=RAIL_LINK>
                <span class="truncate">{entry.page_title}</span>
            </a>
        </li>
    })
}

fn link_of(
    category: Category,
    current_slug: &str,
    current_motion: Option<&str>,
) -> impl IntoView + use<> {
    let is_open = category.slug == current_slug;
    let href = category_path_of(category.slug);
    let count = category.count();
    let current_mark = category_mark_of(is_open, current_motion);
    let has_motions = is_open && !category.motions.is_empty();
    let motions = has_motions.then(|| {
        let motions = category.motions.iter();
        let links = motions.map(|slug| motion_link_of(slug, current_motion));
        view! { <ul class=MOTION_LIST>{links.collect_view()}</ul> }
    });
    view! {
        <a href=href aria-current=current_mark class=RAIL_LINK>
            <span class="truncate">{category.name}</span>
            <span class="text-muted-foreground/80 ms-auto text-[11px] tabular-nums">{count}</span>
        </a>
        {motions}
    }
}

fn family_of(
    family: PublishedFamily,
    current_slug: &str,
    current_motion: Option<&str>,
) -> impl IntoView + use<> {
    let categories = family.categories.into_iter();
    let links = categories.map(|category| link_of(category, current_slug, current_motion));
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-1">
            <p class="text-foreground px-3 pb-1 text-[13px] font-medium">{family.name}</p>
            {links}
        </div>
    }
}

#[component]
pub fn CatalogRail(
    current_slug: &'static str,
    #[prop(optional)] current_motion: Option<&'static str>,
) -> impl IntoView {
    let families = published_families().into_iter();
    let families = families.map(|family| family_of(family, current_slug, current_motion));
    let families = families.collect_view();
    view! {
        <CategoryList
            id="category-rail"
            label="Component categories"
            class="sticky top-20 -ms-3 hidden max-h-[calc(100dvh-6rem)] flex-col gap-5 overflow-y-auto pb-6 lg:flex"
        >
            {families}
        </CategoryList>
    }
}
