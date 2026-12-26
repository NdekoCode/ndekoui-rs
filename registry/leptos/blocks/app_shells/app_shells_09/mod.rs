pub mod article_page;
pub mod contents;
pub mod data;
pub mod model;

use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

use self::article_page::ArticlePage;
use self::contents::Contents;
use self::data::Article;
use self::model::{Reader, anchor_of, read_label_of};

const OUTLINE_LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 block rounded-md px-2 py-1 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[component]
fn Outline(article: &'static Article) -> impl IntoView {
    let links = article
        .parts
        .iter()
        .map(|part| {
            view! {
                <li>
                    <a href=anchor_of(part.id) class=OUTLINE_LINK>
                        {part.title}
                    </a>
                </li>
            }
        })
        .collect_view();
    view! {
        <nav
            aria-label="On this page"
            class="sticky top-0 hidden w-52 shrink-0 self-start px-3 py-9 @5xl/sidebar:block"
        >
            <p class="px-2 pb-1.5 text-xs font-medium">"On this page"</p>
            <ul class="flex flex-col">{links}</ul>
        </nav>
    }
}

#[component]
fn DocsBar(reader: RwSignal<Reader>) -> impl IntoView {
    let article = Memo::new(move |_| reader.with(Reader::article));
    let is_read = Memo::new(move |_| reader.with(|reader| reader.is_read(reader.article().id)));
    view! {
        <header class="flex h-14 shrink-0 items-center gap-2 px-3">
            <SidebarTrigger label="Toggle the contents" />
            <p class="min-w-0 flex-1 truncate text-[13px] font-medium">
                {move || article.get().title}
            </p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-pressed=move || is_read.get().to_string()
                on_click=move |_| reader.update(Reader::toggle_read)
            >
                <Show when=move || is_read.get()>
                    <CheckIcon class="text-success-foreground" />
                </Show>
                {move || read_label_of(is_read.get())}
            </Button>
        </header>
    }
}

#[component]
pub fn AppShells09() -> impl IntoView {
    let reader = RwSignal::new(Reader::new());
    let shown = move || std::iter::once(reader.with(Reader::article));
    let message = Signal::derive(move || reader.with(|reader| reader.spoken.clone()));
    view! {
        <div class="bg-background text-foreground h-dvh w-full overflow-hidden">
            <SidebarProvider class="h-full">
                <Contents reader=reader />
                <SidebarInset>
                    <DocsBar reader=reader />
                    <For each=shown key=|article| article.id let:article>
                        <main class="flex min-h-0 flex-1 overflow-y-auto scroll-smooth motion-reduce:scroll-auto">
                            <ArticlePage article=article reader=reader />
                            <Outline article=article />
                        </main>
                    </For>
                </SidebarInset>
            </SidebarProvider>
            <LiveRegion message=message />
        </div>
    }
}
