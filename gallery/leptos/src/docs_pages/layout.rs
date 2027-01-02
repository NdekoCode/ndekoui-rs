use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowLeftIcon;

use super::blocks::{CLI, MANUAL, PageContext, blocks_view};
use super::code::first_runner;
use super::content::{DocsPage, headings_of};
use super::navigation::{NavigationDesktop, NavigationMobile};
use super::table_of_contents::TableOfContents;
use crate::component_catalog::{CatalogRail, category_path_of};
use crate::components::ui::scroll_area::ScrollArea;
use crate::docs::motion::{MotionCategory, motion_category_of};
use crate::site::scroll::scroll_to_named_target;
use crate::site::site_header::SiteHeader;

const PAGE: &str = "prose prose-zinc dark:prose-invert prose-strong:font-medium prose-h1:mb-3 prose-h1:scroll-m-20 prose-h1:text-[1.75rem] prose-h1:leading-[1.12] prose-h1:font-semibold prose-h1:tracking-[-0.03em] sm:prose-h1:text-4xl [&>h1+p]:text-muted-foreground [&>h1+p]:mt-0 [&>h1+p]:text-base sm:[&>h1+p]:text-lg sm:[&>h1+p]:leading-[1.5] prose-h2:mt-14 prose-h2:scroll-m-20 prose-h2:text-xl prose-h2:font-semibold prose-h2:tracking-[-0.02em] sm:prose-h2:text-2xl prose-h3:scroll-m-20 prose-h3:text-base prose-h3:font-medium prose-h4:scroll-m-20 prose-h5:scroll-m-20 prose-h6:scroll-m-20 prose-code:bg-foreground/[0.06] prose-code:rounded-sm prose-code:px-1 prose-code:py-0.5 prose-code:font-normal prose-code:wrap-break-word prose-code:before:content-none prose-code:after:content-none prose-table:block prose-table:overflow-y-auto max-w-full min-w-0 flex-1 pt-8 pb-16 max-md:w-full lg:pt-12 xl:max-w-2xl";

const BACK_LINK: &str = "not-prose text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 mb-4 flex w-fit items-center gap-1.5 rounded-full text-[13px] font-medium outline-none transition-colors focus-visible:ring-[3px]";

#[component]
fn GuideSide(slug: &'static str) -> impl IntoView {
    view! {
        <NavigationDesktop slug />
        <NavigationMobile slug />
    }
}

#[component]
fn CatalogSide(category: &'static MotionCategory, slug: &'static str) -> impl IntoView {
    view! {
        <div class="hidden w-[12.5rem] shrink-0 self-stretch pt-8 lg:block lg:pt-12">
            <CatalogRail current_slug=category.slug current_motion=slug />
        </div>
    }
}

fn side_of(page: &'static DocsPage) -> AnyView {
    match motion_category_of(page.slug) {
        Some(category) => view! { <CatalogSide category slug=page.slug /> }.into_any(),
        None => view! { <GuideSide slug=page.slug /> }.into_any(),
    }
}

fn back_link_of(page: &'static DocsPage) -> Option<impl IntoView> {
    let category = motion_category_of(page.slug)?;
    let href = category_path_of(category.slug);
    Some(view! {
        <a href=href class=BACK_LINK>
            <ArrowLeftIcon class="size-3.5" />
            {category.name}
        </a>
    })
}

#[component]
pub fn DocsLayout(page: &'static DocsPage) -> impl IntoView {
    document().set_title(page.title);
    let install_tab = RwSignal::new(CLI.to_string());
    let context = PageContext {
        slug: page.slug,
        install_tab,
        runner: RwSignal::new(first_runner()),
    };
    let headings = Memo::new(move |_| {
        let shows_manual = install_tab.with(|tab| tab == MANUAL);
        headings_of(page, shows_manual)
    });
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <SiteHeader is_wide=true />
        <div class="overflow-x-clip">
            <div class="mx-auto flex w-full max-w-7xl flex-col items-start px-4 md:flex-row md:gap-12 md:px-8">
                {side_of(page)}
                <main class=PAGE>{back_link_of(page)} {blocks_view(context, page.blocks)}</main>
                <aside class="sticky top-16 ms-auto hidden h-[calc(100dvh-4rem)] w-[220px] shrink-0 pt-8 lg:pt-12 xl:block">
                    <ScrollArea class="h-full w-full">
                        <TableOfContents headings />
                    </ScrollArea>
                </aside>
            </div>
        </div>
    }
}
