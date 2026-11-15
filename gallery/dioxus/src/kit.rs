//! The primitives of the catalogue in their groups, each with the demo that
//! shows it and the room its preview takes, as `app/kit/kit-groups.ts` and
//! `app/kit/kit-catalog.ts` list them in ndekoui, and the addresses of their
//! pages, as `app/kit/kit-paths.ts` gives them. A group joins the list with
//! its first ported primitive.

mod actions_demos;
mod data_display_demos;
mod feedback_demos;
mod forms_demos;
mod kit_group;
mod kit_item;
mod layout_demos;
mod layout_live;
pub mod page;

use dioxus::prelude::*;

use self::actions_demos::ButtonDemo;
use self::data_display_demos::{BadgeDemo, ChipDemo, KbdDemo};
use self::feedback_demos::SkeletonDemo;
use self::forms_demos::{InputDemo, TextareaDemo};
use self::layout_demos::{CardDemo, SeparatorDemo};
use self::layout_live::AnimatedSizeDemo;

/// Where a primitive's own page lives, as `kitFullPagePathOf` gives it.
pub const KIT_VIEW_PREFIX: &str = "/view/kit/";

/// How much room a primitive's preview takes.
#[allow(dead_code, reason = "no primitive ported so far takes the wide room")]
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

/// Units are told apart by the registry item they show.
impl PartialEq for KitUnit {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// A group of primitives, with a section of its own on the catalogue page.
pub struct KitGroup {
    /// Names the section, such as `actions`.
    pub id: &'static str,
    /// The section's heading.
    pub title: &'static str,
    /// The line under the heading.
    pub description: &'static str,
    /// Its primitives, in catalogue order.
    pub units: &'static [KitUnit],
}

/// Groups are told apart by the section they name.
impl PartialEq for KitGroup {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// The groups that have a ported primitive, in catalogue order.
const KIT_GROUPS: &[KitGroup] = &[
    KitGroup {
        id: "actions",
        title: "Actions",
        description: "Buttons, toggles and the menus they open.",
        units: &[KitUnit {
            name: "button",
            width: PreviewWidth::Full,
            demo: button_demo,
        }],
    },
    KitGroup {
        id: "forms",
        title: "Forms",
        description: "Every way to type, pick and toggle a value, down to a date.",
        units: &[
            KitUnit {
                name: "input",
                width: PreviewWidth::Compact,
                demo: input_demo,
            },
            KitUnit {
                name: "textarea",
                width: PreviewWidth::Compact,
                demo: textarea_demo,
            },
        ],
    },
    KitGroup {
        id: "data-display",
        title: "Data display",
        description: "Labels, people, lists, trees and tables.",
        units: &[
            KitUnit {
                name: "badge",
                width: PreviewWidth::Compact,
                demo: badge_demo,
            },
            KitUnit {
                name: "chip",
                width: PreviewWidth::Compact,
                demo: chip_demo,
            },
            KitUnit {
                name: "kbd",
                width: PreviewWidth::Compact,
                demo: kbd_demo,
            },
        ],
    },
    KitGroup {
        id: "feedback",
        title: "Feedback",
        description: "What is loading, and what just happened.",
        units: &[KitUnit {
            name: "skeleton",
            width: PreviewWidth::Compact,
            demo: skeleton_demo,
        }],
    },
    KitGroup {
        id: "layout",
        title: "Layout",
        description: "Surfaces, lines and panels that hold the rest.",
        units: &[
            KitUnit {
                name: "card",
                width: PreviewWidth::Compact,
                demo: card_demo,
            },
            KitUnit {
                name: "separator",
                width: PreviewWidth::Compact,
                demo: separator_demo,
            },
            KitUnit {
                name: "animated-size",
                width: PreviewWidth::Compact,
                demo: animated_size_demo,
            },
        ],
    },
];

fn button_demo() -> Element {
    rsx! {
        ButtonDemo {}
    }
}

fn input_demo() -> Element {
    rsx! {
        InputDemo {}
    }
}

fn textarea_demo() -> Element {
    rsx! {
        TextareaDemo {}
    }
}

fn badge_demo() -> Element {
    rsx! {
        BadgeDemo {}
    }
}

fn chip_demo() -> Element {
    rsx! {
        ChipDemo {}
    }
}

fn kbd_demo() -> Element {
    rsx! {
        KbdDemo {}
    }
}

fn skeleton_demo() -> Element {
    rsx! {
        SkeletonDemo {}
    }
}

fn card_demo() -> Element {
    rsx! {
        CardDemo {}
    }
}

fn separator_demo() -> Element {
    rsx! {
        SeparatorDemo {}
    }
}

fn animated_size_demo() -> Element {
    rsx! {
        AnimatedSizeDemo {}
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

/// The address of a primitive's own page, as `kitFullPagePathOf` gives it.
pub fn kit_full_page_path_of(name: &str) -> String {
    format!("{KIT_VIEW_PREFIX}{name}")
}

/// Where the link back from a primitive's page points: its tile in the
/// catalogue, as `kitAnchorPathOf` gives it.
pub fn kit_anchor_path_of(name: &str) -> String {
    format!("/kit#{name}")
}
