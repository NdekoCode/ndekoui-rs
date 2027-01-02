use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::catalog::{Category, categories, category_intro_of};
use super::catalog_rail::CatalogRail;
use super::category_list::CategoryList;
use super::component_tile::ComponentTile;
use super::motion_tile::MotionTile;
use super::{aria_current_of, category_path_of};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::docs::motion::motion_width_of;
use crate::kit::page::count_label_of;
use crate::site::page_heading::PageHeading;
use crate::site::preview_note::ListSupport;
use crate::site::scroll::use_scroll_to_named_target;
use crate::site::tile_rows::without_holes;
use crate::site::tray::Tray;
use crate::site::tray_style::TRAY_CELL;

const SUGGEST_URL: &str = "https://github.com/ndekocode/ndekoui/issues/new";

const CATEGORY_LINK: &str = "inline-flex h-8 shrink-0 items-center rounded-full px-3 text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:ring-inset aria-[current=page]:bg-foreground/[0.06] aria-[current=page]:font-medium aria-[current=page]:text-foreground";

const SUGGEST_CELL: &str = "col-span-full flex flex-col items-start gap-3 p-5 sm:flex-row sm:items-center sm:justify-between";

#[component]
fn CategoryLink(category: Category, current_slug: &'static str) -> Element {
    let is_current = category.slug == current_slug;
    let href = category_path_of(category.slug);
    rsx! {
        a { href, "aria-current": aria_current_of(is_current), class: CATEGORY_LINK,
            "{category.name}"
        }
    }
}

#[component]
fn SuggestComponent(category_name: &'static str) -> Element {
    rsx! {
        aside { class: cn(&[TRAY_CELL, SUGGEST_CELL]),
            div { class: "flex flex-col gap-1",
                h2 { class: "text-sm font-semibold", "Missing something in {category_name}?" }
                p { class: "text-muted-foreground text-[13px]",
                    "Describe it in an issue and it joins the list of what comes next."
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                class: "rounded-full",
                href: SUGGEST_URL,
                "Suggest a component"
            }
        }
    }
}

#[component]
pub fn CategoryPage(category: Category) -> Element {
    use_scroll_to_named_target();
    let count = count_label_of(category.count(), "component", "components");
    let Category {
        slug,
        name,
        pages,
        motions,
    } = category;
    let page_widths = pages.iter().map(|page| page.width);
    let motion_widths = motions.iter().map(|slug| motion_width_of(slug));
    let widths: Vec<_> = page_widths.chain(motion_widths).collect();
    let mut placed = without_holes(&widths).into_iter();
    let placed_pages: Vec<_> = pages.iter().zip(placed.by_ref()).collect();
    let placed_motions = motions.iter().copied().zip(placed);
    rsx! {
        document::Title { "{name} components for Leptos, Dioxus, GPUI and Tailwind CSS - ndekoui" }
        div { class: "grid gap-10 lg:grid-cols-[12.5rem_minmax(0,1fr)]",
            CatalogRail { current_slug: slug }
            div { class: "flex min-w-0 flex-col gap-8",
                PageHeading {
                    title: name,
                    lead: "{count}.",
                    description: category_intro_of(slug),
                    action: rsx! {
                        ListSupport {}
                    },
                }
                CategoryList {
                    id: "category-row",
                    label: "Categories",
                    class: "relative -mx-4 flex [scrollbar-width:none] gap-1 overflow-x-auto px-4 md:-mx-6 md:px-6 lg:hidden",
                    for item in categories() {
                        CategoryLink { key: "{item.slug}", category: item, current_slug: slug }
                    }
                }
                Tray { class: "sm:grid-cols-6",
                    for (page, width) in placed_pages {
                        ComponentTile { key: "{page.name}", page, width }
                    }
                    for (slug, width) in placed_motions {
                        MotionTile { key: "{slug}", slug, width }
                    }
                    SuggestComponent { category_name: name }
                }
            }
        }
    }
}
