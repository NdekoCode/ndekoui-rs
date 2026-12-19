use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FolderIcon, FolderOpenIcon, Icon, IconProps};

const LAYER: &str = "text-muted-foreground size-4 transition-[opacity,scale,filter] duration-150 ease-(--ease-out-strong) [grid-area:1/1]";

const GONE_WHEN_OPEN: &str = "in-aria-[expanded=true]:scale-60 in-aria-[expanded=true]:opacity-0 in-aria-[expanded=true]:blur-[2px]";

const GONE_WHEN_CLOSED: &str = "in-aria-[expanded=false]:scale-60 in-aria-[expanded=false]:opacity-0 in-aria-[expanded=false]:blur-[2px]";

const LEAF: &str = "text-muted-foreground size-4";

/// Two glyphs in one cell, `closed` then `open`. The swap reads
/// `aria-expanded` on the row around it, so it needs no state and costs no
/// script.
pub fn opening_glyph(closed: Icon, open: Icon) -> AnyView {
    let closed_class = cn(&[LAYER, GONE_WHEN_OPEN]);
    let open_class = cn(&[LAYER, GONE_WHEN_CLOSED]);
    let closed_props = IconProps::builder().class(closed_class).build();
    let open_props = IconProps::builder().class(open_class).build();
    view! {
        <span class="grid shrink-0">
            {closed(closed_props)}
            {open(open_props)}
        </span>
    }
    .into_any()
}

/// A folder that opens with its row.
pub fn folder_glyph() -> AnyView {
    opening_glyph(FolderIcon, FolderOpenIcon)
}

/// A folder that opens with its row, or `leaf`, such as `FileIcon`.
pub fn entry_glyph(is_folder: bool, leaf: Icon) -> AnyView {
    if is_folder {
        return folder_glyph();
    }
    let leaf_props = IconProps::builder().class(LEAF).build();
    leaf(leaf_props)
}
