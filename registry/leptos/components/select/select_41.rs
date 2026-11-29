use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList,
    ComboboxSelectTrigger, ItemLabel,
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

/// The label the trigger shows for one row's value.
fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `FRAMEWORKS`.
fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

fn draw_framework(framework: ItemLabel) -> AnyView {
    let value = framework.value;
    let text = framework.label;
    view! { <ComboboxItem value=value>{text.clone()}</ComboboxItem> }.into_any()
}

/// A search field at the top of the list narrows the options.
#[component]
pub fn Select41() -> impl IntoView {
    let items = frameworks_item_labels();
    let each = Callback::new(draw_framework);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Framework"</FieldLabel>
            <Combobox items=items>
                <ComboboxSelectTrigger placeholder="Pick a framework" />
                <ComboboxContent class="flex flex-col p-0">
                    <div
                        class="hairline-b border-border flex h-10 shrink-0 items-center gap-2 px-3"
                    >
                        <SearchIcon class="text-muted-foreground size-4 shrink-0" />
                        <ComboboxInput
                            attr:aria-label="Search frameworks"
                            attr:placeholder="Search frameworks"
                            class="h-full px-0"
                        />
                    </div>
                    <ComboboxEmpty>"No framework matches your search."</ComboboxEmpty>
                    <ComboboxList class="max-h-64 overflow-y-auto p-1 empty:hidden" each=each />
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
