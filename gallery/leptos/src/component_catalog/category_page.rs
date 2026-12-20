//! The page of one category, as `app/components/[category]/page.tsx` lays it
//! out: the rail of categories, the category's name and line, then a tile
//! for each of its components. An address such as
//! `/components/button#button-01` lands on that component's tile.

use leptos::prelude::*;

use super::catalog::{Category, categories, category_intro_of};
use super::catalog_rail::CatalogRail;
use super::component_tile::ComponentTile;
use super::{aria_current_of, category_path_of};
use crate::component_pages::ComponentPage;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::scroll_to_named_target;

/// Where someone asks for a component that is missing.
const SUGGEST_URL: &str = "https://github.com/ndekocode/ndekoui/issues/new";

/// A link of the row of categories that a narrow screen shows in place of
/// the rail.
const CATEGORY_LINK: &str = "inline-flex h-7 shrink-0 items-center rounded-full px-3 text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 aria-[current=page]:bg-foreground aria-[current=page]:font-medium aria-[current=page]:text-background";

fn link_of(category: Category, current_slug: &str) -> impl IntoView + use<> {
    let is_current = category.slug == current_slug;
    let href = category_path_of(category.slug);
    view! {
        <a href=href aria-current=aria_current_of(is_current) class=CATEGORY_LINK>
            {category.name}
        </a>
    }
}

fn tile_of(page: &'static ComponentPage) -> impl IntoView {
    view! { <ComponentTile page /> }
}

#[component]
fn SuggestComponent(category_name: &'static str) -> impl IntoView {
    let subject = category_name.to_lowercase();
    let question = format!("Missing a {subject} pattern?");
    view! {
        <aside class="bg-foreground/[0.025] flex flex-col items-start gap-3 rounded-xl p-6 sm:flex-row sm:items-center sm:justify-between">
            <div class="flex flex-col gap-1">
                <h2 class="text-sm font-semibold">{question}</h2>
                <p class="text-muted-foreground text-[13px]">
                    "Describe it in an issue and it joins the list of what comes next."
                </p>
            </div>
            <Button variant=ButtonVariant::Outline href=SUGGEST_URL>
                "Suggest a component"
            </Button>
        </aside>
    }
}

#[component]
pub fn CategoryPage(category: Category) -> impl IntoView {
    let page_title = format!(
        "{} components for Leptos, Dioxus and Tailwind CSS - ndekoui",
        category.name
    );
    document().set_title(&page_title);
    let count = count_label_of(category.pages.len(), "component", "components");
    let links = categories().into_iter();
    let links = links.map(|item| link_of(item, category.slug));
    let links = links.collect_view();
    let tiles = category.pages.iter().map(tile_of);
    let tiles = tiles.collect_view();
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="grid gap-10 lg:grid-cols-[12.5rem_minmax(0,1fr)]">
            <CatalogRail current_slug=category.slug />
            <div class="flex min-w-0 flex-col gap-8">
                <header class="flex flex-col gap-1">
                    <div class="flex flex-wrap items-center gap-x-4 gap-y-1">
                        <p class="text-primary-ink text-xs font-medium">{count}</p>
                        <FrameworkSupport />
                    </div>
                    <h1 class="text-2xl font-semibold text-balance sm:text-3xl">{category.name}</h1>
                    <p class="text-muted-foreground max-w-xl text-[13px] text-balance">
                        {category_intro_of(category.slug)}
                    </p>
                </header>
                <nav
                    aria-label="Categories"
                    class="-mx-2 flex gap-1 overflow-x-auto px-2 pb-1 lg:hidden"
                >
                    {links}
                </nav>
                <div class="grid grid-cols-1 gap-4 sm:grid-cols-6">{tiles}</div>
                <SuggestComponent category_name=category.name />
            </div>
        </div>
    }
}
