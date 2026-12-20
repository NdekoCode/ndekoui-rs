use dioxus::prelude::*;

use self::parts::motion_chips::MotionChips;
use crate::components::combobox::{
    Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxInputGroup,
    ComboboxItem, ComboboxList, ComboboxValue, ItemLabel,
};
use crate::components::field::{Field, FieldLabel};

struct Framework {
    value: &'static str,
    label: &'static str,
    disabled: bool,
}

const FRAMEWORKS: &[Framework] = &[
    Framework {
        value: "nextjs",
        label: "Next.js",
        disabled: false,
    },
    Framework {
        value: "sveltekit",
        label: "SvelteKit",
        disabled: false,
    },
    Framework {
        value: "nuxt",
        label: "Nuxt",
        disabled: true,
    },
    Framework {
        value: "remix",
        label: "Remix",
        disabled: false,
    },
    Framework {
        value: "astro",
        label: "Astro",
        disabled: false,
    },
    Framework {
        value: "angular",
        label: "Angular",
        disabled: false,
    },
    Framework {
        value: "vue",
        label: "Vue.js",
        disabled: false,
    },
    Framework {
        value: "react",
        label: "React",
        disabled: false,
    },
    Framework {
        value: "ember",
        label: "Ember.js",
        disabled: false,
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
        disabled: false,
    },
    Framework {
        value: "eleventy",
        label: "Eleventy",
        disabled: true,
    },
    Framework {
        value: "solid",
        label: "SolidJS",
        disabled: false,
    },
    Framework {
        value: "preact",
        label: "Preact",
        disabled: false,
    },
    Framework {
        value: "qwik",
        label: "Qwik",
        disabled: false,
    },
    Framework {
        value: "alpine",
        label: "Alpine.js",
        disabled: false,
    },
    Framework {
        value: "lit",
        label: "Lit",
        disabled: false,
    },
];

/// How many frameworks are chosen at first, from the top of the list.
const INITIAL_COUNT: usize = 2;

/// The label the chips show for one row's value.
fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels of the values of `FRAMEWORKS`.
fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

/// The values chosen at first: the first frameworks of the list.
fn initial_values() -> Vec<String> {
    let first = &FRAMEWORKS[..INITIAL_COUNT];
    first
        .iter()
        .map(|framework| framework.value.to_string())
        .collect()
}

/// The row that holds `value`.
fn framework_of(value: &str) -> Option<&'static Framework> {
    FRAMEWORKS.iter().find(|framework| framework.value == value)
}

/// The input's placeholder: none once a framework is chosen.
fn placeholder_of(chosen: &[String]) -> &'static str {
    if !chosen.is_empty() {
        return "";
    }
    "Select frameworks"
}

/// The chips of the chosen frameworks, then the input.
fn draw_chosen(selected: Vec<String>) -> Element {
    let placeholder = placeholder_of(&selected);
    rsx! {
        MotionChips { items: frameworks_item_labels(), values: selected }
        ComboboxInput { "placeholder": placeholder }
    }
}

fn draw_framework(item: ItemLabel) -> Element {
    let found = framework_of(&item.value);
    let is_disabled = found.is_some_and(|framework| framework.disabled);
    rsx! {
        ComboboxItem { key: "{item.value}", value: item.value, disabled: is_disabled, "{item.label}" }
    }
}

/// A multiple select whose chosen frameworks show as chips in the field.
/// A chip scales in and out, and the others slide to close the gap.
#[component]
pub fn Select46() -> Element {
    let items = frameworks_item_labels();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Frameworks" }
            Combobox { items, multiple: true, default_value: initial_values(),
                ComboboxInputGroup {
                    ComboboxChips { class: "relative",
                        ComboboxValue { render: draw_chosen }
                    }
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
