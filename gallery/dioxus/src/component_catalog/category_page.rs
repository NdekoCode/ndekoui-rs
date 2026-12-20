//! The page of one category, as `app/components/[category]/page.tsx` lays it
//! out: the rail of categories, the category's name and line, then a tile
//! for each of its components. An address such as
//! `/components/button#button-01` lands on that component's tile.

use dioxus::prelude::*;

use super::catalog::{Category, categories, category_intro_of};
use super::catalog_rail::CatalogRail;
use super::component_tile::ComponentTile;
use super::{aria_current_of, category_path_of};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::use_scroll_to_named_target;

/// Where someone asks for a component that is missing.
const SUGGEST_URL: &str = "https://github.com/ndekocode/ndekoui/issues/new";

/// A link of the row of categories that a narrow screen shows in place of
/// the rail.
const CATEGORY_LINK: &str = "inline-flex h-7 shrink-0 items-center rounded-full px-3 text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 aria-[current=page]:bg-foreground aria-[current=page]:font-medium aria-[current=page]:text-background";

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
    let subject = category_name.to_lowercase();
    rsx! {
        aside { class: "bg-foreground/[0.025] flex flex-col items-start gap-3 rounded-xl p-6 sm:flex-row sm:items-center sm:justify-between",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-sm font-semibold", "Missing a {subject} pattern?" }
                p { class: "text-muted-foreground text-[13px]",
                    "Describe it in an issue and it joins the list of what comes next."
                }
            }
            Button { variant: ButtonVariant::Outline, href: SUGGEST_URL, "Suggest a component" }
        }
    }
}

#[component]
pub fn CategoryPage(category: Category) -> Element {
    use_scroll_to_named_target();
    let Category { slug, name, pages } = category;
    let count = count_label_of(pages.len(), "component", "components");
    let intro = category_intro_of(slug);
    rsx! {
        document::Title { "{name} components for Leptos, Dioxus and Tailwind CSS - ndekoui" }
        div { class: "grid gap-10 lg:grid-cols-[12.5rem_minmax(0,1fr)]",
            CatalogRail { current_slug: slug }
            div { class: "flex min-w-0 flex-col gap-8",
                header { class: "flex flex-col gap-1",
                    div { class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                        p { class: "text-primary-ink text-xs font-medium", "{count}" }
                        FrameworkSupport {}
                    }
                    h1 { class: "text-2xl font-semibold text-balance sm:text-3xl", "{name}" }
                    p { class: "text-muted-foreground max-w-xl text-[13px] text-balance",
                        "{intro}"
                    }
                }
                nav {
                    "aria-label": "Categories",
                    class: "-mx-2 flex gap-1 overflow-x-auto px-2 pb-1 lg:hidden",
                    for item in categories() {
                        CategoryLink { key: "{item.slug}", category: item, current_slug: slug }
                    }
                }
                div { class: "grid grid-cols-1 gap-4 sm:grid-cols-6",
                    for page in pages {
                        ComponentTile { key: "{page.name}", page }
                    }
                }
                SuggestComponent { category_name: name }
            }
        }
    }
}
