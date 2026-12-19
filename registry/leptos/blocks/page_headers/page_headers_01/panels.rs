use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CheckIcon, CircleDashedIcon, CircleIcon, FileSpreadsheetIcon, FileTextIcon, Icon, IconProps,
    LayersIcon, LoaderCircleIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::{
    ACTIVITY, ActivityItem, FILES, FileKind, MEMBERS, MILESTONES, Milestone, MilestoneState,
    PROJECT, ProjectFile, TASKS, Task, TaskState,
};

const SECTION_TITLE: &str = "text-[13px] font-medium";

const SURFACE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LIST: &str = "flex flex-col p-1";

const RECENT_COUNT: usize = 4;

fn milestone_glyph_of(state: MilestoneState) -> AnyView {
    match state {
        MilestoneState::Done => {
            view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any()
        }
        MilestoneState::Current => {
            view! { <span class="bg-primary size-2 rounded-full"></span> }.into_any()
        }
        MilestoneState::Upcoming => {
            view! { <CircleDashedIcon class="text-muted-foreground size-3.5" /> }.into_any()
        }
    }
}

fn milestone_tray_of(state: MilestoneState) -> &'static str {
    match state {
        MilestoneState::Done => "bg-success/10",
        MilestoneState::Current => "bg-primary/10",
        MilestoneState::Upcoming => "bg-foreground/[0.05]",
    }
}

fn task_label_of(state: TaskState) -> &'static str {
    match state {
        TaskState::Todo => "To do",
        TaskState::Doing => "In progress",
        TaskState::Done => "Done",
    }
}

fn task_color_of(state: TaskState) -> &'static str {
    match state {
        TaskState::Todo => "var(--muted-foreground)",
        TaskState::Doing => "var(--info)",
        TaskState::Done => "var(--success)",
    }
}

fn task_glyph_of(state: TaskState) -> Icon {
    match state {
        TaskState::Todo => CircleIcon,
        TaskState::Doing => LoaderCircleIcon,
        TaskState::Done => CheckIcon,
    }
}

fn file_glyph_of(kind: FileKind) -> Icon {
    match kind {
        FileKind::Drawing => LayersIcon,
        FileKind::Sheet => FileSpreadsheetIcon,
        FileKind::Document => FileTextIcon,
    }
}

fn activity_row_of(item: &'static ActivityItem) -> impl IntoView + use<> {
    view! {
        <li class="flex items-start gap-3 px-3 py-2.5">
            <Avatar seed=item.person class="size-6" />
            <p class="min-w-0 flex-1 text-[13px] text-pretty">
                <span class="font-medium">{item.person}</span>
                " "
                <span class="text-muted-foreground">{item.action}</span>
                " "
                {item.target}
            </p>
            <span class="text-muted-foreground shrink-0 text-xs">{item.when}</span>
        </li>
    }
}

fn milestone_row_of(milestone: &'static Milestone) -> impl IntoView + use<> {
    let tray = milestone_tray_of(milestone.state);
    let tray_class = cn(&[
        "flex size-6 shrink-0 items-center justify-center rounded-full",
        tray,
    ]);
    let glyph = milestone_glyph_of(milestone.state);
    view! {
        <li class="flex items-center gap-3 rounded-lg px-3 py-2.5">
            <span class=tray_class>{glyph}</span>
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{milestone.title}</span>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{milestone.date}</span>
        </li>
    }
}

fn member_of(member: &'static &'static str) -> impl IntoView + use<> {
    let name = *member;
    view! {
        <li class="bg-foreground/[0.025] flex items-center gap-2.5 rounded-xl px-3 py-2">
            <Avatar seed=name class="size-6" />
            <span class="truncate text-[13px]">{name}</span>
        </li>
    }
}

fn task_row_of(task: &'static Task) -> impl IntoView + use<> {
    let glyph_of = task_glyph_of(task.state);
    let glyph = glyph_of(
        IconProps::builder()
            .class("text-muted-foreground size-4 shrink-0")
            .build(),
    );
    let color = task_color_of(task.state);
    let label = task_label_of(task.state);
    view! {
        <li class="flex items-center gap-3 rounded-lg px-3 py-2.5">
            {glyph}
            <span class="min-w-0 flex-1 truncate text-[13px]">{task.title}</span>
            <Chip color=color class="@max-md:sr-only">
                {label}
            </Chip>
            <span class="text-muted-foreground hidden w-12 shrink-0 text-end text-xs tabular-nums @sm:inline">
                {task.due}
            </span>
            <Avatar seed=task.owner attr:role="img" attr:aria-label=task.owner class="size-5" />
        </li>
    }
}

fn file_row_of(file: &'static ProjectFile) -> impl IntoView + use<> {
    let glyph_of = file_glyph_of(file.kind);
    let glyph = glyph_of(
        IconProps::builder()
            .class("text-muted-foreground size-3.5")
            .build(),
    );
    let byline = format!("{}, {}", file.updated_by, file.updated);
    view! {
        <li class="flex items-center gap-3 rounded-lg px-3 py-2.5">
            <span class="keycap-3d flex size-7 shrink-0 items-center justify-center rounded-md">
                {glyph}
            </span>
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{file.name}</span>
                <span class="text-muted-foreground truncate text-xs">{byline}</span>
            </div>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{file.size}</span>
        </li>
    }
}

/// What the project is, its milestones, the latest activity and the team.
#[component]
pub fn OverviewPanel() -> impl IntoView {
    let list_class = cn(&[SURFACE, LIST]);
    let milestones = MILESTONES.iter().map(milestone_row_of);
    let milestones = milestones.collect_view();
    let recent = &ACTIVITY[..RECENT_COUNT];
    let recent = recent.iter().map(activity_row_of);
    let recent = recent.collect_view();
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    view! {
        <div class="flex flex-col gap-8">
            <section class="flex flex-col gap-2">
                <h2 class=SECTION_TITLE>"About this project"</h2>
                <p class="text-muted-foreground max-w-2xl text-sm leading-relaxed text-pretty">
                    {PROJECT.summary}
                </p>
            </section>
            <section class="flex flex-col gap-2">
                <h2 class=SECTION_TITLE>"Milestones"</h2>
                <ol class=list_class.clone()>{milestones}</ol>
            </section>
            <section class="flex flex-col gap-2">
                <h2 class=SECTION_TITLE>"Recent activity"</h2>
                <ul class=list_class>{recent}</ul>
            </section>
            <section class="flex flex-col gap-2">
                <h2 class=SECTION_TITLE>"Team"</h2>
                <ul class="grid gap-2 @md:grid-cols-2 @3xl:grid-cols-3">{members}</ul>
            </section>
        </div>
    }
}

/// The open tasks first, each with its state, due date and owner.
#[component]
pub fn TasksPanel() -> impl IntoView {
    let list_class = cn(&[SURFACE, LIST]);
    let shown = format!(
        "Showing {} of {} tasks, open ones first",
        TASKS.len(),
        PROJECT.tasks_total
    );
    let rows = TASKS.iter().map(task_row_of);
    let rows = rows.collect_view();
    view! {
        <section class="flex flex-col gap-2">
            <p class="text-muted-foreground text-xs tabular-nums">{shown}</p>
            <ul class=list_class>{rows}</ul>
        </section>
    }
}

/// The project's files, with who changed them last and their size.
#[component]
pub fn FilesPanel() -> impl IntoView {
    let list_class = cn(&[SURFACE, LIST]);
    let rows = FILES.iter().map(file_row_of);
    let rows = rows.collect_view();
    view! { <ul class=list_class>{rows}</ul> }
}

/// Everything the team did on the project, latest first.
#[component]
pub fn ActivityPanel() -> impl IntoView {
    let list_class = cn(&[SURFACE, LIST]);
    let rows = ACTIVITY.iter().map(activity_row_of);
    let rows = rows.collect_view();
    view! { <ul class=list_class>{rows}</ul> }
}
