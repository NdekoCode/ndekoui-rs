//! The select's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

/// The priorities the demo offers, as label and value.
const PRIORITIES: [(&str, &str); 4] = [
    ("Urgent", "urgent"),
    ("High", "high"),
    ("Medium", "medium"),
    ("Low", "low"),
];

/// The labels the trigger shows for the priorities.
fn priority_labels() -> Vec<ItemLabel> {
    PRIORITIES
        .iter()
        .map(|(label, value)| ItemLabel::new(*value, *label))
        .collect()
}

/// A labelled select of priorities, Medium picked.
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

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <SelectDemo /> }.into_any()
}
