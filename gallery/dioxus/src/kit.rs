//! The primitives of the catalogue, each with the demo that shows it and the
//! room its preview takes, as `app/kit/kit-catalog.ts` lists them in ndekoui,
//! and the addresses of their pages, as `app/kit/kit-paths.ts` gives them. A
//! group joins the list with its first ported primitive.

mod actions_demos;

use dioxus::prelude::*;

use self::actions_demos::ButtonDemo;

/// Where a primitive's own page lives, as `kitFullPagePathOf` gives it.
pub const KIT_VIEW_PREFIX: &str = "/view/kit/";

/// How much room a primitive's preview takes.
#[allow(dead_code, reason = "the primitives ported so far take the full width")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreviewWidth {
    Compact,
    Wide,
    Full,
}

/// One primitive of the catalogue.
pub struct KitUnit {
    /// The registry item it shows.
    pub name: &'static str,
    /// The room its preview takes.
    pub width: PreviewWidth,
    /// Draws its demo.
    pub demo: fn() -> Element,
}

/// A group of primitives, as `app/kit/kit-groups.ts` lists them.
pub struct KitGroup {
    /// Its primitives, in catalogue order.
    pub units: &'static [KitUnit],
}

/// The groups that have a ported primitive, in catalogue order.
const KIT_GROUPS: &[KitGroup] = &[KitGroup {
    units: &[KitUnit {
        name: "button",
        width: PreviewWidth::Full,
        demo: button_demo,
    }],
}];

fn button_demo() -> Element {
    rsx! {
        ButtonDemo {}
    }
}

/// The primitive called `name`, when the catalogue has a demo for it.
pub fn kit_unit_of(name: &str) -> Option<&'static KitUnit> {
    for group in KIT_GROUPS {
        let unit = group.units.iter().find(|unit| unit.name == name);
        if unit.is_some() {
            return unit;
        }
    }
    None
}

/// Where the link back from a primitive's page points: its tile in the
/// catalogue, as `kitAnchorPathOf` gives it.
pub fn kit_anchor_path_of(name: &str) -> String {
    format!("/kit#{name}")
}
