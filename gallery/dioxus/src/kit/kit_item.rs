use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::{KitUnit, PreviewWidth, kit_full_page_path_of};
use crate::registry::RegistryItem;
use crate::site::preview_stage::PreviewStage;
use crate::site::tile_header::{TileHeader, TitleTag};
use crate::site::tray_style::TRAY_CELL;

const TILE: &str = "flex min-w-0 scroll-mt-32 flex-col";

const STAGE: &str = "min-h-48 flex-1";

pub fn width_class_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "sm:col-span-6 xl:col-span-3",
        PreviewWidth::Wide | PreviewWidth::Full => "sm:col-span-6",
    }
}

fn stage_padding_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "px-4 py-10",
        PreviewWidth::Wide => "px-3 py-8 sm:p-8",
        PreviewWidth::Full => "px-3 py-6 sm:p-8",
    }
}

#[component]
pub fn KitItem(
    item: &'static RegistryItem,
    unit: &'static KitUnit,
    width: PreviewWidth,
) -> Element {
    let full_page_path = kit_full_page_path_of(item.name);
    let width_class = width_class_of(width);
    let tile_class = cn(&[TILE, width_class]);
    let stage_padding = stage_padding_of(width);
    let stage_class = cn(&[TRAY_CELL, STAGE, stage_padding]);
    let item_name = item.name;
    let demo = unit.demo;
    rsx! {
        article { id: "{item_name}", class: "{tile_class}",
            TileHeader {
                title: item.title,
                title_as: TitleTag::H3,
                name: item_name,
                full_page_href: full_page_path,
            }
            PreviewStage { class: stage_class, {demo()} }
        }
    }
}
