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

const INSET_FIELD: &str = "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 max-w-xs gap-0 pt-2 has-focus-visible:border-foreground/30 has-focus-visible:ring-ring/25 has-focus-visible:ring-[3px] has-data-popup-open:border-foreground/30 has-data-disabled:cursor-not-allowed has-data-disabled:opacity-50";

const BARE_TRIGGER: &str = "h-7 bg-transparent shadow-none ring-0 focus-visible:border-transparent focus-visible:ring-0 data-popup-open:border-transparent dark:bg-transparent dark:focus-visible:border-transparent";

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

/// The label lives inside the field, above the value.
#[component]
pub fn Select29() -> impl IntoView {
    let frameworks = move || {
        let frameworks = FRAMEWORKS.iter().map(framework_of);
        frameworks.collect_view()
    };
    let items = frameworks_item_labels();
    view! {
        <Field class=INSET_FIELD>
            <FieldLabel class="px-2.5 text-xs">"Framework"</FieldLabel>
            <Select items=items>
                <SelectTrigger class=BARE_TRIGGER>
                    <SelectValue placeholder="Pick a framework" />
                </SelectTrigger>
                <SelectContent>{frameworks}</SelectContent>
            </Select>
        </Field>
    }
}
