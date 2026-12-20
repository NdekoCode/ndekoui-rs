use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

use super::data::SAMPLE_NOTE;
use super::doc_blocks::DocBlocks;
use super::heading_id_of;
use super::install::InstallControls;
use super::on_this_page::OnThisPage;
use super::page_footer::PageFooter;
use super::pages::{DocPage as DocPageContent, PageId, Section};

const HEADING: &str = "rounded-sm text-xl font-semibold text-balance";

fn section_of(
    section: &'static Section,
    base_id: &str,
    install: InstallControls,
    on_open_page: EventHandler<PageId>,
) -> Element {
    let id = heading_id_of(base_id, section.id);
    let class = cn(&[HEADING, FOCUS_RING]);
    rsx! {
        section { key: "{section.id}", class: "flex flex-col gap-4",
            h2 {
                id,
                "data-heading": section.id,
                tabindex: "-1",
                class,
                "{section.title}"
            }
            DocBlocks { blocks: section.blocks, install, on_open_page }
        }
    }
}

/// A page of the docs: where it sits, its sections, the pages around it and, beside it, its
/// contents.
#[component]
pub fn DocPage(
    page: &'static DocPageContent,
    active_id: &'static str,
    pressed: Option<&'static str>,
    install: InstallControls,
    base_id: String,
    on_jump: EventHandler<&'static str>,
    on_open_page: EventHandler<PageId>,
    on_open_home: EventHandler<()>,
) -> Element {
    let open_home = move |event: MouseEvent| {
        event.prevent_default();
        on_open_home.call(());
    };
    rsx! {
        div { class: "mx-auto grid max-w-5xl gap-10 px-4 py-8 @2xl:px-8 @5xl:grid-cols-[minmax(0,1fr)_11rem]",
            article { class: "flex min-w-0 flex-col gap-10",
                header { class: "flex flex-col gap-4",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink { href: "#home", onclick: open_home, "Docs" }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { "{page.category}" }
                            BreadcrumbSeparator {}
                            BreadcrumbItem {
                                BreadcrumbPage { "{page.title}" }
                            }
                        }
                    }
                    h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                        "{page.title}"
                    }
                    p { class: "text-muted-foreground text-base leading-7 text-pretty",
                        "{page.lead}"
                    }
                }
                for section in page.sections.iter() {
                    {section_of(section, &base_id, install, on_open_page)}
                }
                PageFooter { page_id: page.id, pressed, on_open: on_open_page }
                p { class: "text-muted-foreground text-xs", "{SAMPLE_NOTE}" }
            }
            aside { class: "hidden @5xl:block",
                div { class: "sticky top-6",
                    OnThisPage {
                        sections: page.sections,
                        active_id,
                        base_id: base_id.clone(),
                        on_jump,
                    }
                }
            }
        }
    }
}
