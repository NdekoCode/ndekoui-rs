use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::TravelGroup;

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
    on_open_page: Callback<PageId>,
) -> impl IntoView + use<> {
    let id = heading_id_of(base_id, section.id);
    let class = cn(&[HEADING, FOCUS_RING]);
    view! {
        <section class="flex flex-col gap-4">
            <h2 id=id data-heading=section.id tabindex="-1" class=class>
                {section.title}
            </h2>
            <DocBlocks blocks=section.blocks install=install on_open_page=on_open_page />
        </section>
    }
}

/// A page of the docs: where it sits, its sections, the pages around it and, beside it, its
/// contents.
#[component]
pub fn DocPage(
    page: &'static DocPageContent,
    #[prop(into)] active_id: Signal<&'static str>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    install: InstallControls,
    base_id: String,
    /// The group of the contents' marker, which outlives the page.
    marker: TravelGroup,
    on_jump: Callback<&'static str>,
    on_open_page: Callback<PageId>,
    on_open_home: Callback<()>,
) -> impl IntoView {
    let open_home = move |event: MouseEvent| {
        event.prevent_default();
        on_open_home.run(());
    };
    let section_base = base_id.clone();
    let sections = move || {
        let sections = page
            .sections
            .iter()
            .map(|section| section_of(section, &section_base, install, on_open_page));
        sections.collect_view()
    };
    let header = view! {
        <header class="flex flex-col gap-4">
            <Breadcrumb>
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href="#home" on:click=open_home>
                            "Docs"
                        </BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>{page.category}</BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbPage>{page.title}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">{page.title}</h1>
            <p class="text-muted-foreground text-base leading-7 text-pretty">{page.lead}</p>
        </header>
    }
    .into_any();
    view! {
        <div class="mx-auto grid max-w-5xl gap-10 px-4 py-8 @2xl:px-8 @5xl:grid-cols-[minmax(0,1fr)_11rem]">
            <article class="flex min-w-0 flex-col gap-10">
                {header}
                {sections}
                <PageFooter page_id=page.id pressed=pressed on_open=on_open_page />
                <p class="text-muted-foreground text-xs">{SAMPLE_NOTE}</p>
            </article>
            <aside class="hidden @5xl:block">
                <div class="sticky top-6">
                    <OnThisPage
                        sections=page.sections
                        active_id=active_id
                        base_id=base_id
                        on_jump=on_jump
                        marker=marker
                    />
                </div>
            </aside>
        </div>
    }
}
