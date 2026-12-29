use dioxus::prelude::*;

use super::code_dialog::CodeDialog;
use super::full_page_button::FullPageButton;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TitleTag {
    #[default]
    H2,
    H3,
}

const TITLE: &str = "truncate text-[13px] font-medium";

const FULL_PAGE_BUTTON: &str = "text-muted-foreground -my-1 size-6";

fn heading_of(title: &'static str, title_as: TitleTag) -> Element {
    match title_as {
        TitleTag::H2 => rsx! {
            h2 { class: TITLE, "{title}" }
        },
        TitleTag::H3 => rsx! {
            h3 { class: TITLE, "{title}" }
        },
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
) -> Element {
    let heading = heading_of(title, title_as);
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
            CodeDialog { title, item_name: name }
        }
    }
}
