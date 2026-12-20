//! A component's tile on its category's page, as
//! `app/components/_catalog/component-tile.tsx` draws it: a primitive's tile
//! (`kit/kit_item.rs`) with a little less room at full width. The demo is
//! drawn once the tile comes near the window.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::component_pages::{ComponentPage, full_page_path_of};
use crate::kit::PreviewWidth;
use crate::kit::kit_item::{STAGE, TRAY, width_class_of};
use crate::site::lazy_preview::LazyPreview;
use crate::site::tile_header::TileHeader;

/// The room around a component on its stage, as `STAGE_CLASSES` gives it.
fn stage_padding_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "px-4 py-10",
        PreviewWidth::Wide => "px-3 py-8 sm:p-8",
        PreviewWidth::Full => "px-3 py-6 sm:p-6",
    }
}

#[component]
pub fn ComponentTile(page: &'static ComponentPage) -> impl IntoView {
    let width_class = width_class_of(page.width);
    let tray_class = cn(&[TRAY, width_class]);
    let stage_padding = stage_padding_of(page.width);
    let stage_class = cn(&[STAGE, stage_padding]);
    let full_page_path = full_page_path_of(page.category, page.name);
    let demo = page.demo;
    view! {
        <article id=page.name class=tray_class>
            <TileHeader title=page.title name=page.name full_page_href=full_page_path />
            <LazyPreview class=stage_class>{demo()}</LazyPreview>
        </article>
    }
}
