use dioxus::prelude::*;
use ndekoui_dioxus::icons::BookOpenIcon;

use super::code_dialog::{CodeDialog, WIDE_TILE_ICON};
use super::full_page_button::FullPageButton;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TitleTag {
    #[default]
    H2,
    H3,
}

const TITLE: &str = "truncate text-[13px] font-medium";

const TITLE_LINK: &str = "focus-visible:ring-ring/25 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

const FULL_PAGE_BUTTON: &str = "text-muted-foreground -my-1 size-6";

fn title_of(title: &'static str, docs_href: Option<String>) -> Element {
    let Some(href) = docs_href else {
        return rsx! { "{title}" };
    };
    rsx! {
        a { href, class: TITLE_LINK, "{title}" }
    }
}

fn heading_of(content: Element, title_as: TitleTag) -> Element {
    match title_as {
        TitleTag::H2 => rsx! {
            h2 { class: TITLE, {content} }
        },
        TitleTag::H3 => rsx! {
            h3 { class: TITLE, {content} }
        },
    }
}

fn docs_button_of(href: String, title: &'static str) -> Element {
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    rsx! {
        a { href, aria_label: "Docs of {title}", class,
            BookOpenIcon { class: WIDE_TILE_ICON }
            "Docs"
        }
    }
}

fn full_page_button_of(href: String, title: &'static str) -> Element {
    rsx! {
        FullPageButton { href, title, class: FULL_PAGE_BUTTON }
    }
}

#[component]
pub fn TileHeader(
    title: &'static str,
    name: &'static str,
    #[props(default)] title_as: TitleTag,
    #[props(into)] full_page_href: Option<String>,
    #[props(into)] docs_href: Option<String>,
) -> Element {
    let heading = heading_of(title_of(title, docs_href.clone()), title_as);
    let docs_button = docs_href.map(|href| docs_button_of(href, title));
    let full_page_button = full_page_href.map(|href| full_page_button_of(href, title));
    rsx! {
        header { class: "@container/tile-header flex items-center gap-3 py-1.5 ps-3.5 pe-0.5",
            div { class: "flex min-w-0 flex-1 flex-col",
                {heading}
                div { class: "flex min-w-0 items-center gap-0.5",
                    p { class: "text-muted-foreground truncate font-mono text-[11px]",
                        "{name}"
                    }
                    {full_page_button}
                }
            }
            div { class: "flex shrink-0 items-center gap-1",
                {docs_button}
                CodeDialog { title, item_name: name }
            }
        }
    }
}
