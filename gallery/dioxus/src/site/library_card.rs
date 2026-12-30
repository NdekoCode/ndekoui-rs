use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BlocksIcon, ComponentIcon, Icon, LayersIcon, LayoutIcon};

use super::navigation::{LibraryKind, LibrarySection, grouped_count_of};
use super::tray::corner_tiles_of;

pub const LIBRARY_CARD: &str = "group bg-foreground/[0.04] hover:bg-foreground/[0.06] data-highlighted:bg-foreground/[0.06] focus-visible:ring-ring/40 relative flex h-28 flex-col overflow-hidden rounded-lg p-3 text-left outline-none transition-colors focus-visible:ring-[3px] sm:h-32";

const LABEL: &str = "text-foreground relative text-[13px] font-medium";

pub fn library_icon_of(kind: LibraryKind) -> Icon {
    match kind {
        LibraryKind::Components => ComponentIcon,
        LibraryKind::Blocks => BlocksIcon,
        LibraryKind::Templates => LayoutIcon,
        LibraryKind::Primitives => LayersIcon,
    }
}

fn label_class_of(is_current: bool) -> String {
    let mut ink = "";
    if is_current {
        ink = "text-primary-ink";
    }
    cn(&[LABEL, ink])
}

#[component]
pub fn LibraryCardBody(section: &'static LibrarySection, is_current: bool) -> Element {
    let count = section.kind.count();
    let count = grouped_count_of(count);
    let icon = library_icon_of(section.kind);
    let corner = corner_tiles_of(icon, "right-2 bottom-2 origin-bottom-right scale-[0.8]");
    rsx! {
        span { class: label_class_of(is_current), {section.label} }
        span { class: "text-muted-foreground relative text-xs tabular-nums", "{count}" }
        {corner}
    }
}
