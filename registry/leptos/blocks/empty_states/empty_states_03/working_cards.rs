use leptos::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;

use super::dashboard_card::DashboardCard;
use super::data::{OPEN_TASKS, OpenTask, Person, TEAM, TeamMember};
use super::people::person_of;

const TASK_TITLE: &str = "min-w-0 flex-1 truncate text-[13px]";

const DONE_TASK_TITLE: &str =
    "min-w-0 flex-1 truncate text-[13px] text-muted-foreground line-through";

const NO_FOCUS: &str = "No task in progress";

fn with_done(tasks: &[OpenTask], task_id: &str, is_done: bool) -> Vec<OpenTask> {
    let updated = tasks.iter().map(|task| {
        if task.id != task_id {
            return *task;
        }
        OpenTask { is_done, ..*task }
    });
    updated.collect()
}

fn open_count_of(tasks: &[OpenTask]) -> usize {
    let open = tasks.iter().filter(|task| !task.is_done);
    open.count()
}

fn is_task_done(tasks: &[OpenTask], task_id: &str) -> bool {
    let found = tasks.iter().find(|task| task.id == task_id);
    let Some(found) = found else {
        return false;
    };
    found.is_done
}

fn task_title_class_of(is_done: bool) -> &'static str {
    if is_done {
        return DONE_TASK_TITLE;
    }
    TASK_TITLE
}

/// A person's avatar at the size of a dashboard row.
#[component]
pub fn PersonAvatar(person: &'static Person) -> impl IntoView {
    view! { <Avatar class="size-6 text-[10px]" seed=person.name /> }
}

fn task_row_of(task: OpenTask, tasks: RwSignal<Vec<OpenTask>>) -> impl IntoView {
    let task_id = task.id;
    let is_done = Signal::derive(move || tasks.with(|tasks| is_task_done(tasks, task_id)));
    let toggle = move |checked: bool| {
        tasks.update(|current| *current = with_done(current, task_id, checked));
    };
    let title_class = move || task_title_class_of(is_done.get());
    view! {
        <li>
            <label class="hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-2.5 rounded-md px-1.5">
                <Checkbox checked=is_done on_checked_change=toggle />
                <span class="text-muted-foreground w-16 shrink-0 text-xs tabular-nums">
                    {task.key}
                </span>
                <span class=title_class>{task.title}</span>
            </label>
        </li>
    }
}

/// The tasks still open for the viewer, each ticked off in place.
#[component]
pub fn OpenTasksCard() -> impl IntoView {
    let tasks = RwSignal::new(OPEN_TASKS.to_vec());
    let open_count = Signal::derive(move || {
        let count = tasks.with(|tasks| open_count_of(tasks));
        count as f64
    });
    let meta = move || {
        view! {
            <span class="inline-flex items-center gap-1 tabular-nums">
                <MotionNumber value=open_count />
                " open"
            </span>
        }
    };
    view! {
        <DashboardCard title="Your open tasks" meta=meta>
            <ul class="-mx-1.5 flex flex-col">
                <For each=move || tasks.get() key=|task| task.id let:task>
                    {task_row_of(task, tasks)}
                </For>
            </ul>
        </DashboardCard>
    }
}

fn team_row_of(member: &'static TeamMember) -> impl IntoView {
    let person = person_of(member.person_id);
    let focus = member.focus.unwrap_or(NO_FOCUS);
    view! {
        <li class="flex items-center gap-2.5">
            <PersonAvatar person=person />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px]">{person.name}</p>
                <p class="text-muted-foreground truncate text-xs">{focus}</p>
            </div>
        </li>
    }
}

/// What each teammate is working on now.
#[component]
pub fn TeamCard() -> impl IntoView {
    let rows = move || {
        let rows = TEAM.iter().map(team_row_of);
        rows.collect_view()
    };
    view! {
        <DashboardCard title="Team" meta=|| "Working on now">
            <ul class="flex flex-col gap-3">{rows}</ul>
        </DashboardCard>
    }
}
