use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::site::library_card::library_icon_of;
use crate::site::navigation::{LIBRARY_SECTIONS, LibrarySection, grouped_count_of};
use crate::site::tray::{CornerTiles, Tray};
use crate::site::tray_style::{TRAY_CELL, TRAY_CELL_LINK};

const CELL: &str = "flex h-44 flex-col justify-between p-5 sm:h-56";

fn cell_view_of(section: &'static LibrarySection) -> impl IntoView {
    let classes = cn(&[TRAY_CELL, TRAY_CELL_LINK, CELL]);
    let count = section.kind.count();
    let count = grouped_count_of(count);
    let icon = library_icon_of(section.kind);
    view! {
        <a href=section.href class=classes>
            <span class="relative flex flex-col gap-0.5">
                <span class="text-base font-medium">{section.label}</span>
                <span class="text-muted-foreground text-[13px]">{section.detail}</span>
            </span>
            <span class="relative text-4xl font-semibold tracking-[-0.03em] tabular-nums">
                {count}
            </span>
            <CornerTiles icon />
        </a>
    }
}

#[component]
pub fn LibraryTray() -> impl IntoView {
    let cells = LIBRARY_SECTIONS.iter().map(cell_view_of);
    view! { <Tray class="sm:grid-cols-2 lg:grid-cols-4">{cells.collect_view()}</Tray> }
}
