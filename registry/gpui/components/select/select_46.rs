use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxInputGroup,
    ComboboxItem, ComboboxList, ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

use super::parts::motion_chips::MotionChips;

#[derive(Clone)]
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

const INITIAL_COUNT: usize = 2;

fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

fn initial_values() -> Vec<String> {
    let first = &FRAMEWORKS[..INITIAL_COUNT];
    first
        .iter()
        .map(|framework| framework.value.to_string())
        .collect()
}

fn framework_of(value: &str) -> Option<&'static Framework> {
    FRAMEWORKS.iter().find(|framework| framework.value == value)
}

fn placeholder_of(chosen: &[String]) -> &'static str {
    if !chosen.is_empty() {
        return "";
    }
    "Select frameworks"
}

fn draw_chosen(selected: Vec<String>) -> AnyElement {
    let placeholder = placeholder_of(&selected);
    MotionChips::new(frameworks_item_labels(), selected)
        .input(ComboboxInput::new().placeholder(placeholder))
        .into_any_element()
}

fn draw_framework(item: ItemLabel) -> AnyElement {
    let found = framework_of(&item.value);
    let is_disabled = found.is_some_and(|framework| framework.disabled);
    ComboboxItem::new()
        .key(item.value.clone())
        .value(item.value.clone())
        .disabled(is_disabled)
        .child(item.label.clone())
        .into_any_element()
}

pub struct Select46 {
    key: Key,
}

component!(Select46);
ndekoui_gpui::default_new!(Select46);

#[allow(dead_code)]
impl Select46 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select46 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Frameworks"))
            .child(
                Combobox::new()
                    .items(items)
                    .multiple(true)
                    .default_value(initial_values())
                    .child(
                        ComboboxInputGroup::new().child(
                            ComboboxChips::new()
                                .look(Look::new().relative())
                                .child(ComboboxValue::new().render(draw_chosen)),
                        ),
                    )
                    .child(
                        ComboboxContent::new()
                            .child(ComboboxEmpty::new().child("No framework matches your search."))
                            .child(
                                ComboboxList::new()
                                    .look(Look::new().empty(|look| look.hidden()))
                                    .each(Callback::new(draw_framework)),
                            ),
                    ),
            )
    }
}
