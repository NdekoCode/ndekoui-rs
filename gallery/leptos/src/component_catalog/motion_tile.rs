use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowRightIcon;

use super::component_tile::{STAGE, TILE, stage_padding_of};
use crate::docs::docs_examples_of;
use crate::docs::motion::{motion_example_path_of, motion_item_name_of, motion_path_of};
use crate::docs_pages::first_example_of;
use crate::kit::PreviewWidth;
use crate::kit::kit_item::width_class_of;
use crate::registry::registry_item_of;
use crate::site::lazy_preview::LazyPreview;
use crate::site::tile_header::TileHeader;
use crate::site::tray_style::TRAY_CELL;

const PAGE_LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 mx-2 my-1 flex h-7 w-fit items-center gap-1 rounded-full px-1.5 text-xs font-medium outline-none transition-colors focus-visible:ring-[3px]";

#[component]
pub fn MotionTile(slug: &'static str, width: PreviewWidth) -> impl IntoView {
    let item = registry_item_of(&motion_item_name_of(slug))?;
    let example = first_example_of(slug)?;
    let entry = docs_examples_of(slug).find(|entry| entry.example == example.name)?;
    let page_path = motion_path_of(slug)?;
    let full_page_path = motion_example_path_of(slug, example.name)?;
    let tile_class = cn(&[TILE, width_class_of(width)]);
    let stage_class = cn(&[TRAY_CELL, STAGE, stage_padding_of(width)]);
    let link_name = format!("Examples and props of {}", entry.page_title);
    let demo = entry.demo;
    Some(view! {
        <article id=item.name class=tile_class>
            <TileHeader title=entry.page_title name=item.name full_page_href=full_page_path />
            <LazyPreview class=stage_class>{demo()}</LazyPreview>
            <a href=page_path aria-label=link_name class=PAGE_LINK>
                "Examples and props"
                <ArrowRightIcon class="size-3" />
            </a>
        </article>
    })
}
