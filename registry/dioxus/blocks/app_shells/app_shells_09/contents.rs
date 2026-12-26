use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LeafIcon, SearchIcon};

use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
};

use super::data::{Article, SECTIONS};
use super::model::Reader;

const METER: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

#[component]
fn ArticleItem(article: &'static Article, reader: Signal<Reader>) -> Element {
    let mut reader = reader;
    let is_active = reader.read().article().id == article.id;
    let is_read = reader.read().is_read(article.id);
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                size: SidebarMenuButtonSize::Sm,
                is_active,
                class: "font-normal",
                onclick: move |_| reader.write().open(article.id),
                span { class: "min-w-0 flex-1 truncate", "{article.title}" }
                if is_read {
                    CheckIcon { class: "text-success-foreground size-3.5" }
                    span { class: "sr-only", "Read" }
                }
            }
        }
    }
}

#[component]
pub fn Contents(reader: Signal<Reader>) -> Element {
    let mut reader = reader;
    let query = reader.read().query.clone();
    let has_no_match = reader.read().has_no_match();
    let mut sections = SECTIONS.to_vec();
    sections.retain(|section| !reader.read().articles_in(section).is_empty());
    let progress = reader.read().progress_text();
    let progress_style = reader.read().progress_style();
    rsx! {
        Sidebar { label: "Guide", width: "17rem",
            SidebarHeader { class: "gap-3 p-3",
                div { class: "flex h-8 items-center gap-2 px-1 text-sm font-semibold",
                    LeafIcon { class: "text-primary-ink size-4" }
                    "Planter guide"
                }
                div { class: "relative",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                    Input {
                        r#type: "search",
                        aria_label: "Filter the pages",
                        placeholder: "Filter the pages",
                        value: query,
                        on_value_change: move |text: String| reader.write().query = text,
                        class: "pl-8",
                    }
                }
            }
            SidebarContent {
                if has_no_match {
                    p { class: "text-muted-foreground px-5 py-3 text-xs", "No page says that. Try a shorter word." }
                }
                for section in sections {
                    SidebarGroup { key: "{section}", class: "py-1",
                        SidebarGroupLabel { "{section}" }
                        SidebarMenu {
                            for article in reader.read().articles_in(section) {
                                ArticleItem { key: "{article.id}", article, reader }
                            }
                        }
                    }
                }
            }
            SidebarFooter { class: "gap-1.5 p-4",
                p { class: "text-muted-foreground text-xs tabular-nums", "{progress}" }
                div { "aria-hidden": "true", class: "bg-foreground/10 h-1.5 overflow-hidden rounded-full",
                    span { class: METER, style: progress_style }
                }
            }
        }
    }
}
