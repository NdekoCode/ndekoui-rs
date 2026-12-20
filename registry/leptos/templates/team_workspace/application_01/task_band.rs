use leptos::prelude::*;

use super::data::{TEAM_NAME, Task};
use super::detail_model::short_date_of;
use super::motion_parts::Swap;
use super::task_glyphs::{IssueTypeGem, StatusGlyph};
use super::task_model::{issue_type_of, key_of, status_of};

/// The strip above the title: the task's type, team, key, creation day and
/// status.
#[component]
pub fn TaskBand(#[prop(into)] task: Signal<Task>) -> impl IntoView {
    let kind = task.with_untracked(|current| current.kind);
    let number = task.with_untracked(|current| current.number);
    let created_at = task.with_untracked(|current| current.created_at.clone());
    let type_name = issue_type_of(kind).name;
    let key = key_of(number);
    let created_date = short_date_of(&created_at);
    let created = format!("Created {created_date}");
    let status = Signal::derive(move || task.with(|current| current.status));
    let status_key = Signal::derive(move || status.get().value().to_string());
    let status_name = move || status_of(status.get()).name;
    view! {
        <div class="bg-foreground/[0.03] text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1.5 rounded-lg px-3 py-2 text-xs">
            <span class="text-foreground flex items-center gap-1.5 font-medium">
                <IssueTypeGem kind=kind />
                {type_name}
            </span>
            <span>{TEAM_NAME}</span>
            <span class="tabular-nums">{key}</span>
            <span>{created}</span>
            <span class="text-foreground ms-auto flex items-center gap-1.5">
                <Swap swap_key=status_key>
                    <StatusGlyph status=status />
                </Swap>
                {status_name}
            </span>
        </div>
    }
}
