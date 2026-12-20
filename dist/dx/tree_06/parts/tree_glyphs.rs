use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FolderIcon, FolderOpenIcon, Icon, IconProps};

const LAYER: &str = "text-muted-foreground size-4 transition-[opacity,scale,filter] duration-150 ease-(--ease-out-strong) [grid-area:1/1]";

const GONE_WHEN_OPEN: &str = "in-aria-[expanded=true]:scale-60 in-aria-[expanded=true]:opacity-0 in-aria-[expanded=true]:blur-[2px]";

const GONE_WHEN_CLOSED: &str = "in-aria-[expanded=false]:scale-60 in-aria-[expanded=false]:opacity-0 in-aria-[expanded=false]:blur-[2px]";

const LEAF: &str = "text-muted-foreground size-4";

/// Two glyphs in one cell, `closed` then `open`. The swap reads
/// `aria-expanded` on the row around it, so it needs no state and costs no
/// script.
pub fn opening_glyph(closed: Icon, open: Icon) -> Element {
    let closed_class = cn(&[LAYER, GONE_WHEN_OPEN]);
    let open_class = cn(&[LAYER, GONE_WHEN_CLOSED]);
    let closed_props = IconProps {
        class: Some(closed_class),
        ..Default::default()
    };
    let open_props = IconProps {
        class: Some(open_class),
        ..Default::default()
    };
    rsx! {
        span { class: "grid shrink-0",
            {closed(closed_props)}
            {open(open_props)}
        }
    }
}

/// A folder that opens with its row.
pub fn folder_glyph() -> Element {
    opening_glyph(FolderIcon, FolderOpenIcon)
}

/// A folder that opens with its row, or `leaf`, such as `FileIcon`.
pub fn entry_glyph(is_folder: bool, leaf: Icon) -> Element {
    if is_folder {
        return folder_glyph();
    }
    let leaf_props = IconProps {
        class: Some(LEAF.to_string()),
        ..Default::default()
    };
    leaf(leaf_props)
}
