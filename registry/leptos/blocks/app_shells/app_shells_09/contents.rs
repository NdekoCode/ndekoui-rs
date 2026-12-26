use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LeafIcon, SearchIcon};

use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
};

use super::data::{Article, SECTIONS};
use super::model::Reader;

const METER: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

#[component]
fn ArticleItem(article: &'static Article, reader: RwSignal<Reader>) -> impl IntoView {
    let is_active = Signal::derive(move || reader.with(|reader| reader.article().id == article.id));
    let is_read = Memo::new(move |_| reader.with(|reader| reader.is_read(article.id)));
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton
                size=SidebarMenuButtonSize::Sm
                is_active=is_active
                class="font-normal"
                on_click=move |_| reader.update(|reader| reader.open(article.id))
            >
                <span class="min-w-0 flex-1 truncate">{article.title}</span>
                <Show when=move || is_read.get()>
                    <CheckIcon class="text-success-foreground size-3.5" />
                    <span class="sr-only">"Read"</span>
                </Show>
            </SidebarMenuButton>
        </SidebarMenuItem>
    }
}

#[component]
fn Section(section: &'static str, reader: RwSignal<Reader>) -> impl IntoView {
    let articles = Memo::new(move |_| reader.with(|reader| reader.articles_in(section)));
    let is_shown = move || articles.with(|articles| !articles.is_empty());
    let rows = move || {
        let articles = articles.get().into_iter();
        articles
            .map(|article| view! { <ArticleItem article=article reader=reader /> })
            .collect_view()
    };
    view! {
        <Show when=is_shown>
            <SidebarGroup class="py-1">
                <SidebarGroupLabel>{section}</SidebarGroupLabel>
                <SidebarMenu>{rows}</SidebarMenu>
            </SidebarGroup>
        </Show>
    }
}

#[component]
pub fn Contents(reader: RwSignal<Reader>) -> impl IntoView {
    let query = Signal::derive(move || reader.with(|reader| reader.query.clone()));
    let has_no_match = Memo::new(move |_| reader.with(Reader::has_no_match));
    let progress = move || reader.with(Reader::progress_text);
    let progress_style = move || reader.with(Reader::progress_style);
    let sections = move || {
        SECTIONS
            .into_iter()
            .map(|section| view! { <Section section=section reader=reader /> })
            .collect_view()
    };
    view! {
        <Sidebar label="Guide" width="17rem">
            <SidebarHeader class="gap-3 p-3">
                <div class="flex h-8 items-center gap-2 px-1 text-sm font-semibold">
                    <LeafIcon class="text-primary-ink size-4" />
                    "Planter guide"
                </div>
                <div class="relative">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                    <Input
                        attr:r#type="search"
                        attr:aria-label="Filter the pages"
                        attr:placeholder="Filter the pages"
                        value=query
                        on_value_change=move |text: String| {
                            reader.update(|reader| reader.query = text);
                        }
                        class="pl-8"
                    />
                </div>
            </SidebarHeader>
            <SidebarContent>
                <Show when=move || has_no_match.get()>
                    <p class="text-muted-foreground px-5 py-3 text-xs">
                        "No page says that. Try a shorter word."
                    </p>
                </Show>
                {sections()}
            </SidebarContent>
            <SidebarFooter class="gap-1.5 p-4">
                <p class="text-muted-foreground text-xs tabular-nums">{progress}</p>
                <div
                    aria-hidden="true"
                    class="bg-foreground/10 h-1.5 overflow-hidden rounded-full"
                >
                    <span class=METER style=progress_style></span>
                </div>
            </SidebarFooter>
        </Sidebar>
    }
}
