use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Status {
    value: &'static str,
    name: &'static str,
    dot_class_name: &'static str,
}

impl PartialEq for Status {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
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
fn draw_status_label(value: String) -> Element {
    let found = STATUSES.iter().find(|status| status.value == value);
    let Some(status) = found else {
        return rsx! { "{value}" };
    };
    rsx! {
        StatusName { status }
    }
}

#[component]
fn StatusName(status: &'static Status) -> Element {
    let class = cn(&["size-2 shrink-0 rounded-full", status.dot_class_name]);
    rsx! {
        span { class: "flex min-w-0 items-center gap-2",
            span { aria_hidden: "true", class }
            span { class: "truncate", "{status.name}" }
        }
    }
}

/// Each status carries a coloured dot, in the list and in the trigger.
#[component]
pub fn Select32() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Status" }
            Select { label_view: draw_status_label, default_value: "completed",
                SelectTrigger {
                    SelectValue { placeholder: "Pick a status" }
                }
                SelectContent {
                    for status in STATUSES.iter() {
                        SelectItem {
                            key: "{status.value}",
                            value: "{status.value}",
                            label: "{status.name}",
                            StatusName { status }
                        }
                    }
                }
            }
        }
    }
}
