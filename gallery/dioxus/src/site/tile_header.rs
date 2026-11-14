//! The header of a catalogue tile, as `app/_site/tile-header.tsx` draws it:
//! the item's title and its name in mono under it.
//!
//! ndekoui's header ends with an outline Code button that opens the item's
//! code and its install command in a dialog. The dialog is a primitive still
//! to port, so for now the header ends with the line of the name.

use dioxus::prelude::*;

/// The heading level of a tile's title.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TitleTag {
    #[default]
    H2,
    /// For a tile under a section that has its own `h2`.
    H3,
}

const TITLE: &str = "truncate text-[13px] font-medium";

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

#[component]
pub fn TileHeader(
    /// The item's title, such as `Button`.
    title: &'static str,
    /// The item's name, such as `button`.
    name: &'static str,
    /// The heading level of the title.
    #[props(default)]
    title_as: TitleTag,
) -> Element {
    let heading = heading_of(title, title_as);
    rsx! {
        header { class: "@container/tile-header flex items-center gap-3 py-1.5 ps-3 pe-0.5",
            div { class: "flex min-w-0 flex-1 flex-col",
                {heading}
                div { class: "flex min-w-0 items-center gap-0.5",
                    p { class: "text-muted-foreground truncate font-mono text-[11px]",
                        "{name}"
                    }
                }
            }
        }
    }
}
