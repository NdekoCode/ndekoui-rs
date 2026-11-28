use leptos::prelude::*;
use ndekoui_leptos::icons::ClockIcon;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Shift {
    value: &'static str,
    label: &'static str,
}

const SHIFTS: [Shift; 3] = [
    Shift {
        value: "morning",
        label: "6:00 AM to 2:00 PM",
    },
    Shift {
        value: "afternoon",
        label: "2:00 PM to 10:00 PM",
    },
    Shift {
        value: "night",
        label: "10:00 PM to 6:00 AM",
    },
];

/// The label the trigger shows for one row's value.
fn shift_item_label(row: &Shift) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `SHIFTS`.
fn shifts_item_labels() -> Vec<ItemLabel> {
    SHIFTS.iter().map(shift_item_label).collect()
}

fn shift_of(shift: &'static Shift) -> impl IntoView + use<> {
    let value = shift.value;
    let text = shift.label;
    view! { <SelectItem value=value>{text}</SelectItem> }
}

/// A clock icon before the value in the trigger.
#[component]
pub fn Select17() -> impl IntoView {
    let shifts = move || {
        let shifts = SHIFTS.iter().map(shift_of);
        shifts.collect_view()
    };
    let items = shifts_item_labels();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Shift"</FieldLabel>
            <Select items=items default_value="morning">
                <SelectTrigger>
                    <ClockIcon class="text-muted-foreground" />
                    <SelectValue placeholder="Pick a shift" />
                </SelectTrigger>
                <SelectContent>{shifts}</SelectContent>
            </Select>
        </Field>
    }
}
