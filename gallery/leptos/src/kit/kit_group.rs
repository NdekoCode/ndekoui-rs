use leptos::prelude::*;

use super::kit_group_nav::kit_group_id_of;
use super::kit_item::KitItem;
use super::{KitGroup, KitUnit};
use crate::registry::{RegistryItem, registry_item_of};
use crate::site::page_heading::GroupHeading;
use crate::site::tile_rows::without_holes;
use crate::site::tray::Tray;

type ShownUnit = (&'static RegistryItem, &'static KitUnit);

fn shown_unit_of(unit: &'static KitUnit) -> Option<ShownUnit> {
    let item = registry_item_of(unit.name)?;
    Some((item, unit))
}

pub fn shown_units_of(group: &'static KitGroup) -> Vec<ShownUnit> {
    group.units.iter().filter_map(shown_unit_of).collect()
}

#[component]
pub fn KitGroupSection(group: &'static KitGroup) -> impl IntoView {
    let section_id = kit_group_id_of(group.id);
    let heading_id = format!("kit-{}", group.id);
    let labelled_by = heading_id.clone();
    let units = shown_units_of(group);
    let widths: Vec<_> = units.iter().map(|(_, unit)| unit.width).collect();
    let widths = without_holes(&widths);
    let tiles = units.into_iter().zip(widths);
    let tiles = tiles.map(|((item, unit), width)| view! { <KitItem item unit width /> });
    let tiles = tiles.collect_view();
    view! {
        <section
            id=section_id
            aria-labelledby=labelled_by
            class="flex scroll-mt-36 flex-col gap-6"
        >
            <GroupHeading id=heading_id title=group.title description=group.description />
            <Tray class="sm:grid-cols-6">{tiles}</Tray>
        </section>
    }
}
