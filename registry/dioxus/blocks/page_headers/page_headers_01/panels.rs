use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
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

fn milestone_glyph_of(state: MilestoneState) -> Element {
    match state {
        MilestoneState::Done => rsx! {
            CheckIcon { class: "text-success-foreground size-3.5" }
        },
        MilestoneState::Current => rsx! {
            span { class: "bg-primary size-2 rounded-full" }
        },
        MilestoneState::Upcoming => rsx! {
            CircleDashedIcon { class: "text-muted-foreground size-3.5" }
        },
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

fn activity_row_of(item: &'static ActivityItem) -> Element {
    rsx! {
        li {
            key: "{item.person}-{item.target}",
            class: "flex items-start gap-3 px-3 py-2.5",
            Avatar { seed: item.person, class: "size-6" }
            p { class: "min-w-0 flex-1 text-[13px] text-pretty",
                span { class: "font-medium", "{item.person}" }
                " "
                span { class: "text-muted-foreground", "{item.action}" }
                " "
                "{item.target}"
            }
            span { class: "text-muted-foreground shrink-0 text-xs", "{item.when}" }
        }
    }
}

fn milestone_row_of(milestone: &'static Milestone) -> Element {
    let tray = milestone_tray_of(milestone.state);
    let tray_class = cn(&[
        "flex size-6 shrink-0 items-center justify-center rounded-full",
        tray,
    ]);
    rsx! {
        li {
            key: "{milestone.title}",
            class: "flex items-center gap-3 rounded-lg px-3 py-2.5",
            span { class: tray_class, {milestone_glyph_of(milestone.state)} }
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{milestone.title}" }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{milestone.date}" }
        }
    }
}

fn member_of(name: &'static str) -> Element {
    rsx! {
        li {
            key: "{name}",
            class: "bg-foreground/[0.025] flex items-center gap-2.5 rounded-xl px-3 py-2",
            Avatar { seed: name, class: "size-6" }
            span { class: "truncate text-[13px]", "{name}" }
        }
    }
}

fn task_row_of(task: &'static Task) -> Element {
    let glyph_of = task_glyph_of(task.state);
    let glyph = glyph_of(IconProps {
        class: Some("text-muted-foreground size-4 shrink-0".to_string()),
        ..Default::default()
    });
    let color = task_color_of(task.state);
    let label = task_label_of(task.state);
    rsx! {
        li {
            key: "{task.title}",
            class: "flex items-center gap-3 rounded-lg px-3 py-2.5",
            {glyph}
            span { class: "min-w-0 flex-1 truncate text-[13px]", "{task.title}" }
            Chip { color, class: "@max-md:sr-only", "{label}" }
            span { class: "text-muted-foreground hidden w-12 shrink-0 text-end text-xs tabular-nums @sm:inline",
                "{task.due}"
            }
            Avatar {
                seed: task.owner,
                role: "img",
                aria_label: task.owner,
                class: "size-5",
            }
        }
    }
}

fn file_row_of(file: &'static ProjectFile) -> Element {
    let glyph_of = file_glyph_of(file.kind);
    let glyph = glyph_of(IconProps {
        class: Some("text-muted-foreground size-3.5".to_string()),
        ..Default::default()
    });
    rsx! {
        li {
            key: "{file.name}",
            class: "flex items-center gap-3 rounded-lg px-3 py-2.5",
            span { class: "keycap-3d flex size-7 shrink-0 items-center justify-center rounded-md",
                {glyph}
            }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{file.name}" }
                span { class: "text-muted-foreground truncate text-xs",
                    "{file.updated_by}, {file.updated}"
                }
            }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{file.size}" }
        }
    }
}

/// What the project is, its milestones, the latest activity and the team.
#[component]
pub fn OverviewPanel() -> Element {
    let list_class = cn(&[SURFACE, LIST]);
    let recent = &ACTIVITY[..RECENT_COUNT];
    rsx! {
        div { class: "flex flex-col gap-8",
            section { class: "flex flex-col gap-2",
                h2 { class: SECTION_TITLE, "About this project" }
                p { class: "text-muted-foreground max-w-2xl text-sm leading-relaxed text-pretty",
                    "{PROJECT.summary}"
                }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: SECTION_TITLE, "Milestones" }
                ol { class: list_class.clone(),
                    for milestone in MILESTONES.iter() {
                        {milestone_row_of(milestone)}
                    }
                }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: SECTION_TITLE, "Recent activity" }
                ul { class: list_class,
                    for item in recent.iter() {
                        {activity_row_of(item)}
                    }
                }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: SECTION_TITLE, "Team" }
                ul { class: "grid gap-2 @md:grid-cols-2 @3xl:grid-cols-3",
                    for name in MEMBERS.iter() {
                        {member_of(name)}
                    }
                }
            }
        }
    }
}

/// The open tasks first, each with its state, due date and owner.
#[component]
pub fn TasksPanel() -> Element {
    let list_class = cn(&[SURFACE, LIST]);
    let shown_count = TASKS.len();
    rsx! {
        section { class: "flex flex-col gap-2",
            p { class: "text-muted-foreground text-xs tabular-nums",
                "Showing {shown_count} of {PROJECT.tasks_total} tasks, open ones first"
            }
            ul { class: list_class,
                for task in TASKS.iter() {
                    {task_row_of(task)}
                }
            }
        }
    }
}

/// The project's files, with who changed them last and their size.
#[component]
pub fn FilesPanel() -> Element {
    let list_class = cn(&[SURFACE, LIST]);
    rsx! {
        ul { class: list_class,
            for file in FILES.iter() {
                {file_row_of(file)}
            }
        }
    }
}

/// Everything the team did on the project, latest first.
#[component]
pub fn ActivityPanel() -> Element {
    let list_class = cn(&[SURFACE, LIST]);
    rsx! {
        ul { class: list_class,
            for item in ACTIVITY.iter() {
                {activity_row_of(item)}
            }
        }
    }
}
