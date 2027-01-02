use dioxus::prelude::*;

use super::catalog::{Category, published_families};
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

fn motion_link_of(slug: &str, current_motion: Option<&str>) -> Option<Element> {
    let href = motion_path_of(slug)?;
    let entry = docs_examples_of(slug).next()?;
    let is_current = current_motion == Some(slug);
    Some(rsx! {
        li {
            a { href, "aria-current": aria_current_of(is_current), class: RAIL_LINK,
                span { class: "truncate", "{entry.page_title}" }
            }
        }
    })
}

#[component]
fn RailLink(
    category: Category,
    current_slug: &'static str,
    current_motion: Option<&'static str>,
) -> Element {
    let is_open = category.slug == current_slug;
    let href = category_path_of(category.slug);
    let count = category.count();
    let current_mark = category_mark_of(is_open, current_motion);
    let has_motions = is_open && !category.motions.is_empty();
    let motions = category.motions.iter();
    let motion_links = motions.filter_map(|slug| motion_link_of(slug, current_motion));
    rsx! {
        a { href, "aria-current": current_mark, class: RAIL_LINK,
            span { class: "truncate", "{category.name}" }
            span { class: "text-muted-foreground/80 ms-auto text-[11px] tabular-nums",
                "{count}"
            }
        }
        if has_motions {
            ul { class: MOTION_LIST, {motion_links} }
        }
    }
}

#[component]
pub fn CatalogRail(current_slug: &'static str, current_motion: Option<&'static str>) -> Element {
    rsx! {
        CategoryList {
            id: "category-rail",
            label: "Component categories",
            class: "sticky top-20 -ms-3 hidden max-h-[calc(100dvh-6rem)] flex-col gap-5 overflow-y-auto pb-6 lg:flex",
            for family in published_families() {
                div { key: "{family.name}", class: "flex flex-col gap-1",
                    p { class: "text-foreground px-3 pb-1 text-[13px] font-medium",
                        "{family.name}"
                    }
                    for category in family.categories {
                        RailLink {
                            key: "{category.slug}",
                            category,
                            current_slug,
                            current_motion,
                        }
                    }
                }
            }
        }
    }
}
