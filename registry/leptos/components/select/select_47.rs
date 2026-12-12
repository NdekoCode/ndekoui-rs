use leptos::prelude::*;

use super::parts::motion_chips::MotionChips;
use crate::components::ui::combobox::{
    Combobox, ComboboxChips, ComboboxClear, ComboboxContent, ComboboxEmpty, ComboboxInput,
    ComboboxInputGroup, ComboboxItem, ComboboxList, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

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

fn draw_framework(item: ItemLabel) -> AnyView {
    let value = item.value;
    let text = item.label;
    view! { <ComboboxItem value=value>{text.clone()}</ComboboxItem> }.into_any()
}

/// A multiple select whose chosen frameworks show as chips, with a button
/// that clears them all. A chip scales in and out, and the others slide to
/// close the gap.
#[component]
pub fn Select47() -> impl IntoView {
    let items = frameworks_item_labels();
    let chip_items = StoredValue::new(items.clone());
    let values = RwSignal::new(Vec::<String>::new());
    let change_values = move |next: Vec<String>| values.set(next);
    let each = Callback::new(draw_framework);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Frameworks"</FieldLabel>
            <Combobox items=items multiple=true value=values on_value_change=change_values>
                <ComboboxInputGroup>
                    <ComboboxChips class="relative flex-1">
                        <MotionChips items=chip_items.get_value() values=values />
                        <ComboboxInput attr:placeholder="Select frameworks" />
                    </ComboboxChips>
                    <ComboboxClear label="Clear all frameworks" class="self-start" />
                </ComboboxInputGroup>
                <ComboboxContent>
                    <ComboboxEmpty>"No framework matches your search."</ComboboxEmpty>
                    <ComboboxList class="empty:hidden" each=each />
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
