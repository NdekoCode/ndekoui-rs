use dioxus::prelude::*;

use super::catalog::{
    Category, PublishedFamily, categories, component_count, family_anchor_of, published_families,
};
use super::category_path_of;
use super::category_thumbnail::CategoryThumbnail;
use crate::docs_pages::MotionHighlights;
use crate::kit::page::count_label_of;
use crate::site::category_tray::{CategoryCell, CategoryTray};
use crate::site::framework_switch::FrameworkSupport;
use crate::site::page_heading::{GroupHeading, PageHeading};
use crate::site::scroll::use_scroll_to_named_target;

const PAGE_TITLE: &str = "Leptos, Dioxus, GPUI and Tailwind CSS components - ndekoui";

const HIGHLIGHTS_TITLE_ID: &str = "see-them-move";

const CELLS_PER_ROW: usize = 4;

fn component_phrase() -> String {
    let variants = count_label_of(component_count(), "component variant", "component variants");
    let family_count = categories().len();
    let families = count_label_of(family_count, "family", "families");
    format!("{variants} across {families}")
}

fn cell_of(category: Category) -> CategoryCell {
    let picture = rsx! {
        CategoryThumbnail { slug: category.slug }
    };
    CategoryCell {
        href: category_path_of(category.slug),
        name: category.name.to_string(),
        count: count_label_of(category.count(), "component", "components"),
        picture,
    }
}

#[component]
fn FamilySection(family: PublishedFamily) -> Element {
    let anchor = family_anchor_of(family.name);
    let title_id = format!("{anchor}-title");
    let cells: Vec<CategoryCell> = family.categories.into_iter().map(cell_of).collect();
    rsx! {
        section {
            id: "{anchor}",
            aria_labelledby: "{title_id}",
            class: "flex scroll-mt-24 flex-col gap-6",
            GroupHeading {
                id: title_id.clone(),
                title: family.name,
                description: family.description,
            }
            CategoryTray { cells, cells_per_row: CELLS_PER_ROW }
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
            PageHeading {
                title: "Components for the screens you build every week",
                lead: "{phrase}.",
                description: "Compositions built on the primitives and grouped by what they do. Open a category to try them, read their code and copy the command that installs them in your project.",
                action: rsx! {
                    FrameworkSupport {}
                },
            }
            for family in published_families() {
                FamilySection { key: "{family.name}", family }
            }
            section {
                aria_labelledby: HIGHLIGHTS_TITLE_ID,
                class: "flex scroll-mt-24 flex-col gap-6",
                GroupHeading {
                    id: HIGHLIGHTS_TITLE_ID,
                    title: "See them move",
                    description: "Six of the animated components, playing. Open one for all its examples and its props.",
                }
                MotionHighlights {}
            }
        }
    }
}
