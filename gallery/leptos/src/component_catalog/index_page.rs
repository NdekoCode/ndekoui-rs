use leptos::prelude::*;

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
use crate::site::scroll::scroll_to_named_target;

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
    let picture = view! { <CategoryThumbnail slug=category.slug /> };
    CategoryCell {
        href: category_path_of(category.slug),
        name: category.name.to_string(),
        count: count_label_of(category.count(), "component", "components"),
        picture: picture.into_any(),
    }
}

fn section_of(family: PublishedFamily) -> impl IntoView {
    let anchor = family_anchor_of(family.name);
    let title_id = format!("{anchor}-title");
    let labelled_by = title_id.clone();
    let cells = family.categories.into_iter().map(cell_of).collect();
    view! {
        <section
            id=anchor
            aria-labelledby=labelled_by
            class="flex scroll-mt-24 flex-col gap-6"
        >
            <GroupHeading id=title_id title=family.name description=family.description />
            <CategoryTray cells cells_per_row=CELLS_PER_ROW />
        </section>
    }
}

#[component]
pub fn ComponentsIndexPage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    let sections = published_families().into_iter().map(section_of);
    let sections = sections.collect_view();
    let phrase = component_phrase();
    let support = || view! { <FrameworkSupport /> };
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="flex flex-col gap-14">
            <PageHeading
                title="Components for the screens you build every week"
                lead=format!("{phrase}.")
                description="Compositions built on the primitives and grouped by what they do. Open a category to try them, read their code and copy the command that installs them in your project."
                action=support
            />
            {sections}
            <section
                aria-labelledby=HIGHLIGHTS_TITLE_ID
                class="flex scroll-mt-24 flex-col gap-6"
            >
                <GroupHeading
                    id=HIGHLIGHTS_TITLE_ID
                    title="See them move"
                    description="Six of the animated components, playing. Open one for all its examples and its props."
                />
                <MotionHighlights />
            </section>
        </div>
    }
}
