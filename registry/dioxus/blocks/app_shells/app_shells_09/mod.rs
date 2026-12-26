pub mod article_page;
pub mod contents;
pub mod data;
pub mod model;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

use self::article_page::ArticlePage;
use self::contents::Contents;
use self::data::Article;
use self::model::{Reader, anchor_of, read_label_of};

const OUTLINE_LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 block rounded-md px-2 py-1 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[component]
fn Outline(article: &'static Article) -> Element {
    rsx! {
        nav { "aria-label": "On this page", class: "sticky top-0 hidden w-52 shrink-0 self-start px-3 py-9 @5xl/sidebar:block",
            p { class: "px-2 pb-1.5 text-xs font-medium", "On this page" }
            ul { class: "flex flex-col",
                for part in article.parts.iter() {
                    li { key: "{part.id}",
                        a { href: anchor_of(part.id), class: OUTLINE_LINK, "{part.title}" }
                    }
                }
            }
        }
    }
}

#[component]
fn DocsBar(reader: Signal<Reader>) -> Element {
    let mut reader = reader;
    let article = reader.read().article();
    let is_read = reader.read().is_read(article.id);
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-2 px-3",
            SidebarTrigger { label: "Toggle the contents" }
            p { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{article.title}" }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                aria_pressed: "{is_read}",
                onclick: move |_| reader.write().toggle_read(),
                if is_read {
                    CheckIcon { class: "text-success-foreground" }
                }
                "{read_label_of(is_read)}"
            }
        }
    }
}

#[component]
pub fn AppShells09() -> Element {
    let reader = use_signal(Reader::new);
    let article = reader.read().article();
    let message = reader.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground h-dvh w-full overflow-hidden",
            SidebarProvider { class: "h-full",
                Contents { reader }
                SidebarInset {
                    DocsBar { reader }
                    for shown in std::iter::once(article) {
                        main {
                            key: "{shown.id}",
                            class: "flex min-h-0 flex-1 overflow-y-auto scroll-smooth motion-reduce:scroll-auto",
                            ArticlePage { article: shown, reader }
                            Outline { article: shown }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
