use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList,
    ComboboxSelectTrigger, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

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

fn draw_framework(framework: ItemLabel) -> AnyElement {
    ComboboxItem::new()
        .key(framework.value.clone())
        .value(framework.value.clone())
        .child(framework.label.clone())
        .into_any_element()
}

pub struct Select41 {
    key: Key,
}

component!(Select41);
ndekoui_gpui::default_new!(Select41);

#[allow(dead_code)]
impl Select41 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select41 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Framework"))
            .child(
                Combobox::new()
                    .items(items)
                    .child(ComboboxSelectTrigger::new().placeholder("Pick a framework"))
                    .child(
                        ComboboxContent::new()
                            .look(Look::new().flex().flex_col().p_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .flex()
                                            .h_10()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_2()
                                            .px_3(),
                                    )
                                    .child(
                                        SearchIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(
                                        ComboboxInput::new()
                                            .look(Look::new().h_full().px_0())
                                            .aria_label("Search frameworks")
                                            .placeholder("Search frameworks"),
                                    ),
                            )
                            .child(ComboboxEmpty::new().child("No framework matches your search."))
                            .child(
                                ComboboxList::new()
                                    .look(
                                        Look::new()
                                            .max_h_64()
                                            .overflow_y_scroll()
                                            .p_1()
                                            .empty(|look| look.hidden()),
                                    )
                                    .each(Callback::new(draw_framework)),
                            ),
                    ),
            )
    }
}
