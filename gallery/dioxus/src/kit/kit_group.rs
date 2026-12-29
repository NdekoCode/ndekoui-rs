use dioxus::prelude::*;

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
pub fn KitGroupSection(group: &'static KitGroup) -> Element {
    let section_id = kit_group_id_of(group.id);
    let heading_id = format!("kit-{}", group.id);
    let units = shown_units_of(group);
    let widths: Vec<_> = units.iter().map(|(_, unit)| unit.width).collect();
    let widths = without_holes(&widths);
    let tiles = units.into_iter().zip(widths);
    rsx! {
        section {
            id: "{section_id}",
            aria_labelledby: "{heading_id}",
            class: "flex scroll-mt-36 flex-col gap-6",
            GroupHeading {
                id: heading_id.clone(),
                title: group.title,
                description: group.description,
            }
            Tray { class: "sm:grid-cols-6",
                for ((item, unit), width) in tiles {
                    KitItem { key: "{item.name}", item, unit, width }
                }
            }
        }
    }
}
