use dioxus::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::task_model::{SCOPES, Scope, ScopeCounts, scope_id_of};

fn count_value_of(counts: ScopeCounts, scope: Scope) -> f64 {
    let count = counts.of(scope);
    count as f64
}

/// The tabs that show the active, done or all tasks, with their counts.
#[component]
pub fn ScopeSwitch(scope: Scope, counts: ScopeCounts, on_change: EventHandler<Scope>) -> Element {
    let change = move |value: String| {
        let picked = scope_id_of(&value);
        if let Some(picked) = picked {
            on_change.call(picked);
        }
    };
    rsx! {
        Tabs { value: scope.value(), on_value_change: change,
            TabsList {
                variant: TabsListVariant::Segmented,
                aria_label: "Which tasks to show",
                for option in SCOPES {
                    TabsTab { key: "{option.id.value()}", value: option.id.value(),
                        "{option.label}"
                        MotionNumber {
                            value: count_value_of(counts, option.id),
                            class: "text-muted-foreground text-xs",
                        }
                    }
                }
            }
        }
    }
}
