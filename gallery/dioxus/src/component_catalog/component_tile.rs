use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::component_pages::{ComponentPage, full_page_path_of};
use crate::kit::PreviewWidth;
use crate::kit::kit_item::{STAGE, TRAY, width_class_of};
use crate::site::lazy_preview::LazyPreview;
use crate::site::tile_header::TileHeader;

fn stage_padding_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "px-4 py-10",
        PreviewWidth::Wide => "px-3 py-8 sm:p-8",
        PreviewWidth::Full => "px-3 py-6 sm:p-6",
    }
}

#[component]
pub fn ComponentTile(page: &'static ComponentPage) -> Element {
    let width_class = width_class_of(page.width);
    let tray_class = cn(&[TRAY, width_class]);
    let stage_padding = stage_padding_of(page.width);
    let stage_class = cn(&[STAGE, stage_padding]);
    let full_page_path = full_page_path_of(page.category, page.name);
    let demo = page.demo;
    let name = page.name;
    rsx! {
        article { id: "{name}", class: "{tray_class}",
            TileHeader { title: page.title, name, full_page_href: full_page_path }
            LazyPreview { class: stage_class, {demo()} }
        }
    }
}
