//! The header of a catalogue tile, as `app/_site/tile-header.tsx` draws it:
//! the item's title, its name in mono under it, and at the end of that line
//! the icon that opens the item on a page of its own.
//!
//! ndekoui's header ends with an outline Code button that opens the item's
//! code and its install command in a dialog. The dialog is a primitive still
//! to port, so for now the header ends with the line of the name.

use dioxus::prelude::*;

use super::full_page_button::FullPageButton;

/// The heading level of a tile's title.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TitleTag {
    #[default]
    H2,
    /// For a tile under a section that has its own `h2`.
    H3,
}

const TITLE: &str = "truncate text-[13px] font-medium";

/// Sits on the line of the item name, where there is room, and leaves that
/// line as tall as it was.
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
    /// The item's title, such as `Button`.
    title: &'static str,
    /// The item's name, such as `button`.
    name: &'static str,
    /// The heading level of the title.
    #[props(default)]
    title_as: TitleTag,
    /// Where the item opens alone on a page of its own, in a new tab.
    #[props(into)]
    full_page_href: Option<String>,
) -> Element {
    let heading = heading_of(title, title_as);
    let full_page_button = full_page_href.map(|href| full_page_button_of(href, title));
    rsx! {
        header { class: "@container/tile-header flex items-center gap-3 py-1.5 ps-3 pe-0.5",
            div { class: "flex min-w-0 flex-1 flex-col",
                {heading}
                div { class: "flex min-w-0 items-center gap-0.5",
                    p { class: "text-muted-foreground truncate font-mono text-[11px]",
                        "{name}"
                    }
                    {full_page_button}
                }
            }
        }
    }
}
