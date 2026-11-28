use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Framework {
    value: &'static str,
    label: &'static str,
    disabled: bool,
}

const FRAMEWORKS: [Framework; 4] = [
    Framework {
        value: "react",
        label: "React",
        disabled: true,
    },
    Framework {
        value: "nextjs",
        label: "Next.js",
        disabled: false,
    },
    Framework {
        value: "astro",
        label: "Astro",
        disabled: true,
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
        disabled: false,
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

fn framework_of(framework: &'static Framework) -> impl IntoView + use<> {
    let value = framework.value;
    let text = framework.label;
    view! { <SelectItem value=value disabled=framework.disabled>{text}</SelectItem> }
}

/// Some options are shown but cannot be picked.
#[component]
pub fn Select27() -> impl IntoView {
    let frameworks = move || {
        let frameworks = FRAMEWORKS.iter().map(framework_of);
        frameworks.collect_view()
    };
    let items = frameworks_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Framework"</FieldLabel>
            <Select items=items default_value="nextjs">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a framework" />
                </SelectTrigger>
                <SelectContent>{frameworks}</SelectContent>
            </Select>
        </Field>
    }
}
