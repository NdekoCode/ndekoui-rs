use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator,
    SelectTrigger, SelectValue,
};

struct Technology {
    value: &'static str,
    label: &'static str,
}

struct Group {
    label: &'static str,
    items: &'static [Technology],
}

const GROUPS: &[Group] = &[
    Group {
        label: "Frontend",
        items: &[
            Technology {
                value: "react",
                label: "React",
            },
            Technology {
                value: "vue",
                label: "Vue",
            },
            Technology {
                value: "angular",
                label: "Angular",
            },
        ],
    },
    Group {
        label: "Backend",
        items: &[
            Technology {
                value: "nodejs",
                label: "Node.js",
            },
            Technology {
                value: "python",
                label: "Python",
            },
            Technology {
                value: "java",
                label: "Java",
            },
        ],
    },
];

/// The label the trigger shows for one row's value.
fn technology_item_label(row: &Technology) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of every group.
fn groups_item_labels() -> Vec<ItemLabel> {
    let rows = GROUPS.iter().flat_map(|group| group.items.iter());
    rows.map(technology_item_label).collect()
}

fn technology_of(technology: &'static Technology) -> impl IntoView + use<> {
    let value = technology.value;
    let text = technology.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

fn group_of(index: usize, group: &'static Group) -> impl IntoView + use<> {
    let is_after_first = index > 0;
    let separator = is_after_first.then(|| view! { <SelectSeparator /> });
    let items = move || {
        let items = group.items.iter().map(technology_of);
        items.collect_view()
    };
    let text = group.label;
    view! {
        {separator}
        <SelectGroup>
            <SelectLabel>{text}</SelectLabel>
            {items}
        </SelectGroup>
    }
}

/// A select whose groups of options are split by a line.
#[component]
pub fn Select26() -> impl IntoView {
    let groups = move || {
        let groups = GROUPS.iter().enumerate();
        let groups = groups.map(|(index, group)| group_of(index, group));
        groups.collect_view()
    };
    let items = groups_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Technology"</FieldLabel>
            <Select items=items default_value="react">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a technology" />
                </SelectTrigger>
                <SelectContent>{groups}</SelectContent>
            </Select>
        </Field>
    }
}
