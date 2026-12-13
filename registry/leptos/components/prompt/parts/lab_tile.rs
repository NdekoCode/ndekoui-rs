use leptos::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::labs::{LabId, lab_of};

/// The tile of a lab's brand, beside its model's name.
#[component]
pub fn LabTile(
    lab: LabId,
    #[prop(optional)] size: BrandTileSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let entry = lab_of(lab);
    view! { <BrandTile brand=entry.brand size=size class=class /> }.into_any()
}
