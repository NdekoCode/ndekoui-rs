use dioxus::prelude::*;

use super::catalog::{Category, published_families};
use super::category_list::CategoryList;
use super::{aria_current_of, category_path_of};

const RAIL_LINK: &str = "flex h-7 shrink-0 items-center gap-2 rounded-full px-3 text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:ring-inset aria-[current=page]:bg-foreground/[0.06] aria-[current=page]:font-medium aria-[current=page]:text-foreground";

#[component]
fn RailLink(category: Category, current_slug: &'static str) -> Element {
    let is_current = category.slug == current_slug;
    let href = category_path_of(category.slug);
    let count = category.pages.len();
    rsx! {
        a { href, "aria-current": aria_current_of(is_current), class: RAIL_LINK,
            span { class: "truncate", "{category.name}" }
            span { class: "text-muted-foreground/80 ms-auto text-[11px] tabular-nums",
                "{count}"
            }
        }
    }
}

#[component]
pub fn CatalogRail(current_slug: &'static str) -> Element {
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
                        RailLink { key: "{category.slug}", category, current_slug }
                    }
                }
            }
        }
    }
}
