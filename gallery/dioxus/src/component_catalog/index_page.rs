//! The first page of the component catalogue, as `app/components/page.tsx`
//! lays it out: the counts, the title and a line about the components, then
//! each family with a card for each of its categories.

use dioxus::prelude::*;

use super::catalog::{
    Category, PublishedFamily, categories, component_count, family_anchor_of, published_families,
};
use super::category_path_of;
use super::category_thumbnail::CategoryThumbnail;
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::use_scroll_to_named_target;

const PAGE_TITLE: &str = "Leptos and Dioxus components for Tailwind CSS - ndekoui";

const CARD: &str = "group bg-card hairline-ring ring-border hover:bg-foreground/[0.015] focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-2 pb-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,box-shadow] outline-none focus-visible:ring-[3px]";

/// How many components the catalogue has, in how many families of variants,
/// as `componentCountPhraseOf` words it.
fn component_phrase() -> String {
    let variants = count_label_of(component_count(), "component variant", "component variants");
    let family_count = categories().len();
    let families = count_label_of(family_count, "family", "families");
    format!("{variants} across {families}")
}

#[component]
fn CategoryCard(category: Category) -> Element {
    let href = category_path_of(category.slug);
    let count = count_label_of(category.pages.len(), "component", "components");
    rsx! {
        li {
            a { href, class: CARD,
                CategoryThumbnail { slug: category.slug }
                span { class: "flex items-baseline justify-between gap-2 px-1",
                    span { class: "text-[13px] font-medium", "{category.name}" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
                }
            }
        }
    }
}

#[component]
fn FamilySection(family: PublishedFamily) -> Element {
    let anchor = family_anchor_of(family.name);
    rsx! {
        section { id: "{anchor}", class: "flex scroll-mt-24 flex-col gap-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-base font-semibold", "{family.name}" }
                p { class: "text-muted-foreground text-[13px]", "{family.description}" }
            }
            ul { class: "grid gap-x-4 gap-y-6 sm:grid-cols-2 lg:grid-cols-4",
                for category in family.categories {
                    CategoryCard { key: "{category.slug}", category }
                }
            }
        }
    }
}

#[component]
pub fn ComponentsIndexPage() -> Element {
    use_scroll_to_named_target();
    let phrase = component_phrase();
    rsx! {
        document::Title { "{PAGE_TITLE}" }
        div { class: "flex flex-col gap-14",
            header { class: "grid gap-6 md:grid-cols-2 md:items-end",
                div { class: "flex flex-col gap-2",
                    div { class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                        p { class: "text-primary-ink text-xs font-medium", "{phrase}" }
                        FrameworkSupport {}
                    }
                    h1 { class: "text-3xl font-semibold text-balance sm:text-4xl",
                        "Components for the screens you build every week"
                    }
                }
                p { class: "text-muted-foreground max-w-md text-[13px] text-pretty md:justify-self-end",
                    "Compositions built on the primitives and grouped by what they do. Open a category to try them, read their code and copy the command that installs them in your project."
                }
            }
            for family in published_families() {
                FamilySection { key: "{family.name}", family }
            }
        }
    }
}
