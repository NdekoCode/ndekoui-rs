use dioxus::prelude::*;

use super::kit_item::KitItem;
use super::{KitGroup, KitUnit};
use crate::registry::{RegistryItem, registry_item_of};

fn shown_unit_of(unit: &'static KitUnit) -> Option<(&'static RegistryItem, &'static KitUnit)> {
    let item = registry_item_of(unit.name)?;
    Some((item, unit))
}

#[component]
pub fn KitGroupSection(group: &'static KitGroup) -> Element {
    let heading_id = format!("kit-{}", group.id);
    let shown_units = group.units.iter().filter_map(shown_unit_of);
    rsx! {
        section { aria_labelledby: "{heading_id}", class: "flex flex-col gap-5",
            div { class: "flex flex-col gap-1",
                h2 {
                    id: "{heading_id}",
                    class: "scroll-mt-20 text-base font-semibold",
                    {group.title}
                }
                p { class: "text-muted-foreground text-[13px]", {group.description} }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-6",
                for (item, unit) in shown_units {
                    KitItem { key: "{item.name}", item, unit }
                }
            }
        }
    }
}
