use dioxus::prelude::*;

use super::blocks::{CLI, MANUAL, PageContext, blocks_view};
use super::code::first_runner;
use super::content::{DocsPage, headings_of};
use super::navigation::{NavigationDesktop, NavigationMobile};
use super::table_of_contents::TableOfContents;
use crate::components::ui::scroll_area::ScrollArea;
use crate::site::scroll::use_scroll_to_named_target;
use crate::site::site_header::SiteHeader;

const PAGE: &str = "prose prose-zinc dark:prose-invert prose-h1:scroll-m-20 prose-h1:text-2xl prose-h1:font-semibold prose-h2:mt-12 prose-h2:scroll-m-20 prose-h2:text-xl prose-h2:font-medium prose-h3:scroll-m-20 prose-h3:text-base prose-h3:font-medium prose-h4:scroll-m-20 prose-h5:scroll-m-20 prose-h6:scroll-m-20 prose-strong:font-medium prose-code:wrap-break-word prose-code:before:content-none prose-code:after:content-none prose-table:block prose-table:overflow-y-auto mr-0 max-w-full min-w-0 flex-1 pt-8 pb-16 lg:pt-12 xl:mr-12 xl:max-w-2xl";

#[component]
pub fn DocsLayout(page: &'static DocsPage) -> Element {
    use_scroll_to_named_target();
    let install_tab = use_signal(|| CLI.to_string());
    let runner = use_signal(first_runner);
    let headings = use_memo(move || {
        let shows_manual = *install_tab.read() == MANUAL;
        headings_of(page, shows_manual)
    });
    let context = PageContext {
        slug: page.slug,
        install_tab,
        runner,
    };
    rsx! {
        document::Title { "{page.title}" }
        SiteHeader {}
        div { class: "overflow-x-clip px-6 lg:px-8",
            div { class: "mx-auto md:max-w-7xl",
                div { class: "mx-auto flex w-full flex-col items-start md:flex-row md:space-x-12",
                    NavigationDesktop { slug: page.slug }
                    NavigationMobile { slug: page.slug }
                    main { class: PAGE, {blocks_view(context, page.blocks)} }
                    aside { class: "sticky top-14 hidden h-[calc(100dvh-(--spacing(16)))] w-[220px] shrink-0 pt-8 lg:pt-12 xl:block",
                        ScrollArea { class: "h-full w-full",
                            TableOfContents { headings }
                        }
                    }
                }
            }
        }
    }
}
