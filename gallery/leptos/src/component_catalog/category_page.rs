use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::catalog::{Category, categories, category_intro_of};
use super::catalog_rail::CatalogRail;
use super::category_list::CategoryList;
use super::component_tile::ComponentTile;
use super::{aria_current_of, category_path_of};
use crate::component_pages::ComponentPage;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::page_heading::PageHeading;
use crate::site::scroll::scroll_to_named_target;
use crate::site::tile_rows::without_holes;
use crate::site::tray::Tray;
use crate::site::tray_style::TRAY_CELL;

const SUGGEST_URL: &str = "https://github.com/ndekocode/ndekoui/issues/new";

const CATEGORY_LINK: &str = "inline-flex h-8 shrink-0 items-center rounded-full px-3 text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:ring-inset aria-[current=page]:bg-foreground/[0.06] aria-[current=page]:font-medium aria-[current=page]:text-foreground";

const SUGGEST_CELL: &str = "col-span-full flex flex-col items-start gap-3 p-5 sm:flex-row sm:items-center sm:justify-between";

fn link_of(category: Category, current_slug: &str) -> impl IntoView + use<> {
    let is_current = category.slug == current_slug;
    let href = category_path_of(category.slug);
    view! {
        <a href=href aria-current=aria_current_of(is_current) class=CATEGORY_LINK>
            {category.name}
        </a>
    }
}

fn tiles_of(pages: &'static [ComponentPage]) -> impl IntoView {
    let widths: Vec<_> = pages.iter().map(|page| page.width).collect();
    let placed = pages.iter().zip(without_holes(&widths));
    let tiles = placed.map(|(page, width)| view! { <ComponentTile page width /> });
    tiles.collect_view()
}

#[component]
fn SuggestComponent(category_name: &'static str) -> impl IntoView {
    let question = format!("Missing something in {category_name}?");
    view! {
        <aside class=cn(&[TRAY_CELL, SUGGEST_CELL])>
            <div class="flex flex-col gap-1">
                <h2 class="text-sm font-semibold">{question}</h2>
                <p class="text-muted-foreground text-[13px]">
                    "Describe it in an issue and it joins the list of what comes next."
                </p>
            </div>
            <Button variant=ButtonVariant::Outline class="rounded-full" href=SUGGEST_URL>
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
    let support = || view! { <FrameworkSupport /> };
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="grid gap-10 lg:grid-cols-[12.5rem_minmax(0,1fr)]">
            <CatalogRail current_slug=category.slug />
            <div class="flex min-w-0 flex-col gap-8">
                <PageHeading
                    title=category.name
                    lead=format!("{count}.")
                    description=category_intro_of(category.slug)
                    action=support
                />
                <CategoryList
                    id="category-row"
                    label="Categories"
                    class="relative -mx-4 flex [scrollbar-width:none] gap-1 overflow-x-auto px-4 md:-mx-6 md:px-6 lg:hidden"
                >
                    {links}
                </CategoryList>
                <Tray class="sm:grid-cols-6">
                    {tiles_of(category.pages)} <SuggestComponent category_name=category.name />
                </Tray>
            </div>
        </div>
    }
}
