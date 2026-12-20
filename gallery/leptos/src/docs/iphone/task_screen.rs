//! The task app of the iPhone examples, as
//! `app/docs/iphone/task-screen.tsx` draws it: a day of tasks to check off,
//! with their progress.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;

struct Task {
    id: &'static str,
    title: &'static str,
    project: &'static str,
    due: Option<&'static str>,
}

const TASKS: [Task; 5] = [
    Task {
        id: "onboarding",
        title: "Review the onboarding copy",
        project: "Design",
        due: Some("10:00"),
    },
    Task {
        id: "invoice",
        title: "Send the October invoice to Halden Studio",
        project: "Finance",
        due: None,
    },
    Task {
        id: "export",
        title: "Fix the date format in exports",
        project: "Web app",
        due: Some("13:30"),
    },
    Task {
        id: "review",
        title: "Prepare the sprint review",
        project: "Team",
        due: Some("15:30"),
    },
    Task {
        id: "venue",
        title: "Confirm the venue with Amara Osei",
        project: "Offsite",
        due: None,
    },
];

const INITIALLY_DONE: &str = "onboarding";

const TITLE: &str = "text-sm transition-colors duration-150";

const DONE_TITLE: &str = "text-muted-foreground line-through";

fn meta_of(task: &Task) -> String {
    let project = task.project;
    let Some(due) = task.due else {
        return project.to_string();
    };
    format!("{project} · {due}")
}

/// `count` as a number. A day never has more than 65 535 tasks.
fn number_of(count: usize) -> f64 {
    let short = u16::try_from(count).unwrap_or(u16::MAX);
    f64::from(short)
}

fn progress_style_of(done_count: usize) -> String {
    let share = number_of(done_count) / number_of(TASKS.len());
    let hidden_percent = (1.0 - share) * 100.0;
    format!("transform:translateX(-{hidden_percent}%)")
}

fn title_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[TITLE, DONE_TITLE]);
    }
    TITLE.to_string()
}

/// `current` with the task in it or out of it.
fn done_after(current: &[&'static str], task_id: &'static str, is_done: bool) -> Vec<&'static str> {
    let others = current.iter().copied().filter(|id| *id != task_id);
    let mut next: Vec<&'static str> = others.collect();
    if is_done {
        next.push(task_id);
    }
    next
}

#[component]
fn TaskRow(task: &'static Task, done_ids: RwSignal<Vec<&'static str>>) -> impl IntoView {
    let is_done = Signal::derive(move || done_ids.with(|ids| ids.contains(&task.id)));
    let set_done = move |checked: bool| {
        done_ids.update(|ids| *ids = done_after(ids, task.id, checked));
    };

    view! {
        <li>
            <label class="flex cursor-pointer items-start gap-3 py-2.5">
                <Checkbox class="mt-0.5" checked=is_done on_checked_change=set_done />
                <span class="flex min-w-0 flex-col gap-0.5">
                    <span class=move || title_class_of(is_done.get())>{task.title}</span>
                    <span class="text-muted-foreground text-xs">{meta_of(task)}</span>
                </span>
            </label>
        </li>
    }
}

#[component]
pub fn TaskScreen() -> impl IntoView {
    let done_ids = RwSignal::new(vec![INITIALLY_DONE]);
    let done_count = Memo::new(move |_| done_ids.with(Vec::len));
    let shown_count = Signal::derive(move || number_of(done_count.get()));
    let rows = TASKS
        .iter()
        .map(|task| view! { <TaskRow task=task done_ids=done_ids /> });

    view! {
        <div class="flex flex-1 flex-col gap-5 px-4 pt-3 pb-4">
            <div class="flex items-start justify-between gap-3">
                <div class="flex flex-col gap-0.5">
                    <span class="text-muted-foreground text-xs">"Thursday 5 November"</span>
                    <p class="text-2xl font-semibold">"Today"</p>
                </div>
                <Avatar seed="Lucas Moreau" />
            </div>
            <div class="flex flex-col gap-2">
                <span class="text-muted-foreground text-xs">
                    <MotionNumber value=shown_count />
                    {format!(" of {} done", TASKS.len())}
                </span>
                <div aria-hidden="true" class="bg-foreground/10 h-1 overflow-hidden rounded-full">
                    <div
                        class="bg-primary h-full rounded-full transition-transform duration-300 ease-(--ease-out-strong)"
                        style=move || progress_style_of(done_count.get())
                    ></div>
                </div>
            </div>
            <ul class="flex flex-col">{rows.collect_view()}</ul>
        </div>
    }
}
