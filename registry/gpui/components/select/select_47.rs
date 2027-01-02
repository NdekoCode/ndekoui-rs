use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxChips, ComboboxClear, ComboboxContent, ComboboxEmpty, ComboboxInput,
    ComboboxInputGroup, ComboboxItem, ComboboxList, ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

use super::parts::motion_chips::MotionChips;

#[derive(Clone)]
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

fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

fn draw_chips(selected: Vec<String>) -> AnyElement {
    MotionChips::new(frameworks_item_labels(), selected)
        .input(ComboboxInput::new().placeholder("Select frameworks"))
        .into_any_element()
}

fn draw_framework(framework: ItemLabel) -> AnyElement {
    ComboboxItem::new()
        .key(framework.value.clone())
        .value(framework.value.clone())
        .child(framework.label.clone())
        .into_any_element()
}

pub struct Select47 {
    key: Key,
}

component!(Select47);
ndekoui_gpui::default_new!(Select47);

#[allow(dead_code)]
impl Select47 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select47 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Frameworks"))
            .child(
                Combobox::new()
                    .items(items)
                    .multiple(true)
                    .child(
                        ComboboxInputGroup::new()
                            .child(
                                ComboboxChips::new()
                                    .look(Look::new().relative().flex_1())
                                    .child(ComboboxValue::new().render(draw_chips)),
                            )
                            .child(
                                ComboboxClear::new()
                                    .look(Look::new().self_start())
                                    .label("Clear all frameworks"),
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
