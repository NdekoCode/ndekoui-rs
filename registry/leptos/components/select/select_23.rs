use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 4] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "nextjs",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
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
    view! { <SelectItem value=value>{text}</SelectItem> }
}

/// An asterisk after the label marks a field the form needs.
#[component]
pub fn Select23() -> impl IntoView {
    let frameworks = move || {
        let frameworks = FRAMEWORKS.iter().map(framework_of);
        frameworks.collect_view()
    };
    let items = frameworks_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel class="gap-1">
                "Framework"
                <span class="text-destructive-ink" aria-hidden="true">"*"</span>
            </FieldLabel>
            <Select items=items default_value="gatsby" required=true>
                <SelectTrigger>
                    <SelectValue placeholder="Pick a framework" />
                </SelectTrigger>
                <SelectContent>{frameworks}</SelectContent>
            </Select>
        </Field>
    }
}
