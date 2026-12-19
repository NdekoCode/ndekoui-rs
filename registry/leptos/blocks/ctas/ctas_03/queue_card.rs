use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::LoaderIcon;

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

fn status_glyph(status: TaskStatus) -> AnyView {
    match status {
        TaskStatus::Done => view! {
            <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
        }
        .into_any(),
        TaskStatus::Replying => view! {
            <LoaderIcon class="text-muted-foreground size-4 animate-spin" />
        }
        .into_any(),
        TaskStatus::Open => view! {
            <span class="hairline-ring ring-foreground/25 size-3.5 rounded-full" />
        }
        .into_any(),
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
fn QueueRow(task: &'static QueueTask, status: Signal<TaskStatus>) -> impl IntoView {
    let word = move || status_word_of(status.get());
    let row_class = move || {
        let dimmed = dimmed_of(status.get());
        cn(&[ROW, dimmed])
    };
    let swap_key = Signal::derive(move || status_key_of(status.get()).to_string());
    let rolled_word = Signal::derive(move || word().to_string());
    let rank = Signal::derive(move || status_rank_of(status.get()));
    view! {
        <li class=row_class>
            <span class="flex size-[18px] shrink-0 items-center justify-center">
                <Swap swap_key=swap_key>{move || status_glyph(status.get())}</Swap>
            </span>
            <span class="min-w-0 flex-1 truncate text-[13px]">
                <span class="sr-only">{word} ": "</span>
                {task.title}
            </span>
            <span aria-hidden="true" class="text-muted-foreground w-14 shrink-0 text-end text-xs">
                <WordRoll text=rolled_word labels=status_words() value=rank />
            </span>
        </li>
    }
}

/// The sample support queue, clearing one conversation after another, with
/// a running count of the ones done.
#[component]
pub fn QueueCard(
    #[prop(into)] tasks: Signal<Vec<TaskStatus>>,
    #[prop(into)] resolved: Signal<usize>,
) -> impl IntoView {
    let resolved_value = Signal::derive(move || resolved.get() as f64);
    let count_line = format!("of {} done", TASKS.len());
    let row_of = move |(index, task): (usize, &'static QueueTask)| {
        let status = Signal::derive(move || tasks.with(|all| status_at(all, index)));
        view! { <QueueRow task=task status=status /> }
    };
    let entries = TASKS.iter().enumerate();
    let rows = entries.map(row_of);
    let rows = rows.collect_view();
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3">
            <div class="flex items-center justify-between gap-3 px-1">
                <div class="flex min-w-0 items-center gap-2">
                    <h3 class="text-sm font-medium">{QUEUE.title}</h3>
                    <Badge variant=BadgeVariant::Secondary>{QUEUE.badge}</Badge>
                </div>
                <p
                    class="text-muted-foreground flex shrink-0 items-baseline gap-1 text-xs tabular-nums"
                >
                    <MotionNumber value=resolved_value />
                    <span>{count_line}</span>
                </p>
            </div>
            <ul aria-label="Conversations waiting" class="flex flex-col gap-1.5">
                {rows}
            </ul>
        </div>
    }
}
