use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::LoaderIcon;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{QUEUE, QueueTask, TASKS};
use super::session::TaskStatus;

const ROW: &str = "bg-card dark:bg-foreground/[0.06] flex h-11 items-center gap-3 rounded-lg px-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 ease-(--ease-out-strong)";

const STATUS_WORDS: [&str; 3] = ["Open", "Replying", "Done"];

const fn status_word_of(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Open => "Open",
        TaskStatus::Replying => "Replying",
        TaskStatus::Done => "Done",
    }
}

/// The key the glyph swaps on.
const fn status_key_of(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Open => "open",
        TaskStatus::Replying => "replying",
        TaskStatus::Done => "done",
    }
}

/// How far along a status is, so the word rolls forward as a task moves on.
const fn status_rank_of(status: TaskStatus) -> f64 {
    match status {
        TaskStatus::Open => 0.0,
        TaskStatus::Replying => 1.0,
        TaskStatus::Done => 2.0,
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn dimmed_of(status: TaskStatus) -> &'static str {
    if status == TaskStatus::Done {
        return "opacity-60";
    }
    ""
}

fn status_glyph(status: TaskStatus) -> Element {
    match status {
        TaskStatus::Done => rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
            }
        },
        TaskStatus::Replying => rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
        TaskStatus::Open => rsx! {
            span { class: "hairline-ring ring-foreground/25 size-3.5 rounded-full" }
        },
    }
}

fn status_at(tasks: &[TaskStatus], index: usize) -> TaskStatus {
    let found = tasks.get(index);
    let found = found.copied();
    found.unwrap_or(TaskStatus::Open)
}

/// One conversation: its glyph swaps as it is answered, and the word at its
/// end rolls to the new status.
#[component]
fn QueueRow(task: &'static QueueTask, status: TaskStatus) -> Element {
    let word = status_word_of(status);
    let dimmed = dimmed_of(status);
    let row_class = cn(&[ROW, dimmed]);
    rsx! {
        li { class: row_class,
            span { class: "flex size-[18px] shrink-0 items-center justify-center",
                Swap { swap_key: status_key_of(status), {status_glyph(status)} }
            }
            span { class: "min-w-0 flex-1 truncate text-[13px]",
                span { class: "sr-only", "{word}: " }
                "{task.title}"
            }
            span {
                "aria-hidden": "true",
                class: "text-muted-foreground w-14 shrink-0 text-end text-xs",
                WordRoll {
                    text: word,
                    labels: status_words(),
                    value: status_rank_of(status),
                }
            }
        }
    }
}

/// The sample support queue, clearing one conversation after another, with
/// a running count of the ones done.
#[component]
pub fn QueueCard(tasks: Vec<TaskStatus>, resolved: usize) -> Element {
    let resolved_value = resolved as f64;
    let total = TASKS.len();
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3",
            div { class: "flex items-center justify-between gap-3 px-1",
                div { class: "flex min-w-0 items-center gap-2",
                    h3 { class: "text-sm font-medium", "{QUEUE.title}" }
                    Badge { variant: BadgeVariant::Secondary, "{QUEUE.badge}" }
                }
                p { class: "text-muted-foreground flex shrink-0 items-baseline gap-1 text-xs tabular-nums",
                    MotionNumber { value: resolved_value }
                    span { "of {total} done" }
                }
            }
            ul {
                "aria-label": "Conversations waiting",
                class: "flex flex-col gap-1.5",
                for (index, task) in TASKS.iter().enumerate() {
                    QueueRow {
                        key: "{task.id}",
                        task,
                        status: status_at(&tasks, index),
                    }
                }
            }
        }
    }
}
