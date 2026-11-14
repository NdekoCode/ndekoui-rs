//! A group's section on the catalogue page, as `app/kit/kit-group.tsx` draws
//! it: its heading and its line, then a tile for each primitive the registry
//! has, in a row of six columns.

use leptos::prelude::*;

use super::kit_item::KitItem;
use super::{KitGroup, KitUnit};
use crate::registry::registry_item_of;

/// The tile of `unit`, when the registry has its item.
fn tile_of(unit: &'static KitUnit) -> Option<impl IntoView> {
    let item = registry_item_of(unit.name)?;
    let tile = view! { <KitItem item unit /> };
    Some(tile)
}

#[component]
pub fn KitGroupSection(group: &'static KitGroup) -> impl IntoView {
    let heading_id = format!("kit-{}", group.id);
    let labelled_by = heading_id.clone();
    let tiles = group.units.iter().filter_map(tile_of);
    let tiles = tiles.collect_view();
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-5">
            <div class="flex flex-col gap-1">
                <h2 id=heading_id class="scroll-mt-20 text-base font-semibold">
                    {group.title}
                </h2>
                <p class="text-muted-foreground text-[13px]">{group.description}</p>
            </div>
            <div class="grid grid-cols-1 gap-4 sm:grid-cols-6">{tiles}</div>
        </section>
    }
}
