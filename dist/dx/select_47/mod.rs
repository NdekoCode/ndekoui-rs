use dioxus::prelude::*;

use self::parts::motion_chips::MotionChips;
use crate::components::combobox::{
    Combobox, ComboboxChips, ComboboxClear, ComboboxContent, ComboboxEmpty, ComboboxInput,
    ComboboxInputGroup, ComboboxItem, ComboboxList, ComboboxValue, ItemLabel,
};
use crate::components::field::{Field, FieldLabel};

struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: &[Framework] = &[
    Framework {
        value: "nextjs",
        label: "Next.js",
    },
    Framework {
        value: "sveltekit",
        label: "SvelteKit",
    },
    Framework {
        value: "nuxt",
        label: "Nuxt",
    },
    Framework {
        value: "remix",
        label: "Remix",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
    Framework {
        value: "angular",
        label: "Angular",
    },
    Framework {
        value: "vue",
        label: "Vue.js",
    },
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "ember",
        label: "Ember.js",
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
    },
    Framework {
        value: "eleventy",
        label: "Eleventy",
    },
    Framework {
        value: "solid",
        label: "SolidJS",
    },
    Framework {
        value: "preact",
        label: "Preact",
    },
    Framework {
        value: "qwik",
        label: "Qwik",
    },
    Framework {
        value: "alpine",
        label: "Alpine.js",
    },
    Framework {
        value: "lit",
        label: "Lit",
    },
];

/// The label the chips show for one row's value.
fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels of the values of `FRAMEWORKS`.
fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

/// The chips of the chosen frameworks.
fn draw_chips(selected: Vec<String>) -> Element {
    rsx! {
        MotionChips { items: frameworks_item_labels(), values: selected }
    }
}

fn draw_framework(framework: ItemLabel) -> Element {
    rsx! {
        ComboboxItem { key: "{framework.value}", value: framework.value, "{framework.label}" }
    }
}

/// A multiple select whose chosen frameworks show as chips, with a button
/// that clears them all. A chip scales in and out, and the others slide to
/// close the gap.
#[component]
pub fn Select47() -> Element {
    let items = frameworks_item_labels();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Frameworks" }
            Combobox { items, multiple: true,
                ComboboxInputGroup {
                    ComboboxChips { class: "relative flex-1",
                        ComboboxValue { render: draw_chips }
                        ComboboxInput { "placeholder": "Select frameworks" }
                    }
                    ComboboxClear { label: "Clear all frameworks", class: "self-start" }
                }
                ComboboxContent {
                    ComboboxEmpty { "No framework matches your search." }
                    ComboboxList { class: "empty:hidden", each: draw_framework }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
