use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::site::library_card::library_icon_of;
use crate::site::navigation::{LIBRARY_SECTIONS, LibrarySection, grouped_count_of};
use crate::site::tray::{Tray, corner_tiles_of};
use crate::site::tray_style::{TRAY_CELL, TRAY_CELL_LINK};

const CELL: &str = "flex h-44 flex-col justify-between p-5 sm:h-56";

fn cell_view_of(section: &'static LibrarySection) -> Element {
    let classes = cn(&[TRAY_CELL, TRAY_CELL_LINK, CELL]);
    let count = section.kind.count();
    let count = grouped_count_of(count);
    let icon = library_icon_of(section.kind);
    let corner = corner_tiles_of(icon, "");
    rsx! {
        a { href: section.href, class: classes,
            span { class: "relative flex flex-col gap-0.5",
                span { class: "text-base font-medium", {section.label} }
                span { class: "text-muted-foreground text-[13px]", {section.detail} }
            }
            span { class: "relative text-4xl font-semibold tracking-[-0.03em] tabular-nums",
                "{count}"
            }
            {corner}
        }
    }
}

#[component]
pub fn LibraryTray() -> Element {
    rsx! {
        Tray { class: "sm:grid-cols-2 lg:grid-cols-4",
            {LIBRARY_SECTIONS.iter().map(cell_view_of)}
        }
    }
}
