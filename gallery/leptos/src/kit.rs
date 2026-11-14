//! The primitives of the catalogue, each with the demo that shows it and the
//! room its preview takes, as `app/kit/kit-catalog.ts` lists them in ndekoui,
//! and the addresses of their pages, as `app/kit/kit-paths.ts` gives them.

mod actions_demos;

use leptos::prelude::*;

use self::actions_demos::ButtonDemo;

/// Where a primitive's own page lives, as `kitFullPagePathOf` gives it.
pub const KIT_VIEW_PREFIX: &str = "/view/kit/";

/// How much room a primitive's preview takes.
#[derive(Clone, Copy)]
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
    pub demo: fn() -> AnyView,
}

/// The primitives that have a demo, in catalogue order.
const KIT_UNITS: &[KitUnit] = &[KitUnit {
    name: "button",
    width: PreviewWidth::Full,
    demo: button_demo,
}];

fn button_demo() -> AnyView {
    view! { <ButtonDemo /> }.into_any()
}

/// The primitive called `name`, when the catalogue has a demo for it.
pub fn kit_unit_of(name: &str) -> Option<&'static KitUnit> {
    KIT_UNITS.iter().find(|unit| unit.name == name)
}

/// Where the link back from a primitive's page points: its tile in the
/// catalogue, as `kitAnchorPathOf` gives it.
pub fn kit_anchor_path_of(name: &str) -> String {
    format!("/kit#{name}")
}
