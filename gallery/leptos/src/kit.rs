//! The primitives of the catalogue, each with the demo that shows it and the
//! room its preview takes, as `app/kit/kit-catalog.ts` lists them in ndekoui.

mod actions_demos;

use leptos::prelude::*;

use self::actions_demos::ButtonDemo;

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
