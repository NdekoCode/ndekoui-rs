use dioxus::prelude::*;

use super::data::{TEAM_NAME, Task};
use super::detail_model::short_date_of;
use super::motion_parts::Swap;
use super::task_glyphs::{IssueTypeGem, StatusGlyph};
use super::task_model::{issue_type_of, key_of, status_of};

/// The strip above the title: the task's type, team, key, creation day and
/// status.
#[component]
pub fn TaskBand(task: Task) -> Element {
    let type_name = issue_type_of(task.kind).name;
    let key = key_of(task.number);
    let created_date = short_date_of(&task.created_at);
    let status = task.status;
    let status_name = status_of(status).name;
    rsx! {
        div { class: "bg-foreground/[0.03] text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1.5 rounded-lg px-3 py-2 text-xs",
            span { class: "text-foreground flex items-center gap-1.5 font-medium",
                IssueTypeGem { kind: task.kind }
                "{type_name}"
            }
            span { "{TEAM_NAME}" }
            span { class: "tabular-nums", "{key}" }
            span { "Created {created_date}" }
            span { class: "text-foreground ms-auto flex items-center gap-1.5",
                Swap { swap_key: status.value(),
                    StatusGlyph { status }
                }
                "{status_name}"
            }
        }
    }
}
