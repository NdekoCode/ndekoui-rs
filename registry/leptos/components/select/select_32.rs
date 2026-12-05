use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Status {
    value: &'static str,
    name: &'static str,
    dot_class_name: &'static str,
}

const STATUSES: &[Status] = &[
    Status {
        value: "completed",
        name: "Completed",
        dot_class_name: "bg-success",
    },
    Status {
        value: "in-progress",
        name: "In progress",
        dot_class_name: "bg-info",
    },
    Status {
        value: "pending",
        name: "Pending",
        dot_class_name: "bg-warning",
    },
    Status {
        value: "cancelled",
        name: "Cancelled",
        dot_class_name: "bg-muted-foreground",
    },
    Status {
        value: "failed",
        name: "Failed",
        dot_class_name: "bg-destructive",
    },
];

/// The label the trigger shows for a value of `STATUSES`, or the value
/// itself when no row holds it.
fn draw_status_label(value: String) -> AnyView {
    let found = STATUSES.iter().find(|status| status.value == value);
    let Some(status) = found else {
        return value.into_any();
    };
    view! { <StatusName status=status /> }.into_any()
}

fn status_of(status: &'static Status) -> impl IntoView + use<> {
    let value = status.value;
    let label = status.name;
    view! {
        <SelectItem value=value label=label>
            <StatusName status=status />
        </SelectItem>
    }
}

#[component]
fn StatusName(status: &'static Status) -> impl IntoView {
    let class = cn(&["size-2 shrink-0 rounded-full", status.dot_class_name]);
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <span aria-hidden="true" class=class />
            <span class="truncate">{status.name}</span>
        </span>
    }
}

/// Each status carries a coloured dot, in the list and in the trigger.
#[component]
pub fn Select32() -> impl IntoView {
    let statuses = move || {
        let statuses = STATUSES.iter().map(status_of);
        statuses.collect_view()
    };
    let label_view = Callback::new(draw_status_label);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Status"</FieldLabel>
            <Select label_view=label_view default_value="completed">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a status" />
                </SelectTrigger>
                <SelectContent>{statuses}</SelectContent>
            </Select>
        </Field>
    }
}
