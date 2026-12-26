use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const PRIORITIES: [(&str, &str); 4] = [
    ("Urgent", "urgent"),
    ("High", "high"),
    ("Medium", "medium"),
    ("Low", "low"),
];

fn priority_labels() -> Vec<ItemLabel> {
    PRIORITIES
        .iter()
        .map(|(label, value)| ItemLabel::new(*value, *label))
        .collect()
}

#[component]
pub fn SelectDemo() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Priority"</FieldLabel>
            <Select items=priority_labels() default_value="medium">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a priority" />
                </SelectTrigger>
                <SelectContent>
                    {PRIORITIES
                        .iter()
                        .map(|(label, value)| {
                            view! { <SelectItem value=*value>{*label}</SelectItem> }
                        })
                        .collect_view()}
                </SelectContent>
            </Select>
        </Field>
    }
}

pub fn render() -> AnyView {
    view! { <SelectDemo /> }.into_any()
}
