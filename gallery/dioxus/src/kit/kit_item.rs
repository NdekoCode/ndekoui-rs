//! A primitive's tile on the catalogue page, as `app/kit/kit-item.tsx` draws
//! it: a soft tray holding the tile's header and the demo on its stage. The
//! tray spans the columns the primitive's kind needs, as
//! `app/components/_catalog/preview-widths.ts` sets them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::{KitUnit, PreviewWidth, kit_full_page_path_of};
use crate::registry::RegistryItem;
use crate::site::preview_stage::PreviewStage;
use crate::site::tile_header::{TileHeader, TitleTag};

pub const TRAY: &str = "bg-foreground/[0.025] flex min-w-0 scroll-mt-20 flex-col rounded-2xl p-1.5";

pub const STAGE: &str = "bg-card hairline-ring ring-border min-h-48 flex-1 rounded-[calc(var(--radius-2xl)-0.375rem)] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The columns a tile spans, as `widthClassOf` gives them.
pub fn width_class_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "sm:col-span-3 xl:col-span-2",
        PreviewWidth::Wide => "sm:col-span-6 xl:col-span-3",
        PreviewWidth::Full => "sm:col-span-6",
    }
}

/// The room around a demo on its stage, as ndekoui's `STAGE_CLASSES` gives
/// it.
fn stage_padding_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "px-4 py-10",
        PreviewWidth::Wide => "px-3 py-8 sm:p-8",
        PreviewWidth::Full => "px-3 py-6 sm:p-8",
    }
}

#[component]
pub fn KitItem(item: &'static RegistryItem, unit: &'static KitUnit) -> Element {
    let full_page_path = kit_full_page_path_of(item.name);
    let width_class = width_class_of(unit.width);
    let tray_class = cn(&[TRAY, width_class]);
    let stage_padding = stage_padding_of(unit.width);
    let stage_class = cn(&[STAGE, stage_padding]);
    let item_name = item.name;
    let demo = unit.demo;
    rsx! {
        article { id: "{item_name}", class: "{tray_class}",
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
