use dioxus::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::labs::{LabId, lab_of};

/// The tile of a lab's brand, beside its model's answer.
#[component]
pub fn LabTile(
    lab: LabId,
    #[props(default)] size: BrandTileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let entry = lab_of(lab);
    rsx! {
        BrandTile { brand: entry.brand, size, class }
    }
}
